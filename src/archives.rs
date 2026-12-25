//! Where blobs are: which archive of the CDN holds each, and at what offset.

use std::collections::{HashMap, HashSet};
use std::fs;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

use anyhow::{bail, ensure, Context, Result};

use crate::blte::Blte;
use crate::cdn::{Cdn, CdnConfig};
use crate::file::{File, Key};
use crate::util::{hex, parallel, write_whole};

/// Neighbours in an archive this close are fetched in one request.
const MERGE_GAP: u64 = 256 << 10;
const MERGE_MAX: u64 = 16 << 20;

/// An archive index ends in a footer of this size.
const FOOTER: usize = 28;

#[derive(Clone, Debug, PartialEq)]
pub struct Place {
    pub key: [u8; 16],
    /// None: an object of its own.
    pub archive: Option<String>,
    pub offset: u64,
    pub size: u64,
}

/// The archives a build's CDN config names.
pub struct Archives<'a> {
    cdn: &'a Cdn,
    config: &'a CdnConfig,
    jobs: usize,
}

impl<'a> Archives<'a> {
    pub fn new(cdn: &'a Cdn, config: &'a CdnConfig, jobs: usize) -> Self {
        Self { cdn, config, jobs }
    }

    /// The places of the wanted blobs, as far as any index has them.
    pub fn locate(&self, wanted: &HashSet<Key>) -> Result<HashMap<Key, Place>> {
        // (name of the index, whether its blobs are objects of their own)
        let mut sources: Vec<(&String, bool)> = Vec::new();
        if let Some(names) = self.config.get("file-index") {
            sources.extend(names.iter().map(|name| (name, true)));
        }
        let archives = self.config.get("archives").context("no archives")?;
        sources.extend(archives.iter().map(|name| (name, false)));

        let places = Mutex::new(HashMap::new());
        let complete = AtomicBool::new(false);
        parallel(self.jobs, &sources, |&(name, loose)| {
            if complete.load(Ordering::Relaxed) {
                return Ok(());
            }
            let hits = self.search_index(name, loose, wanted)?;
            let mut places = places.lock().unwrap();
            for (key, place) in hits {
                places.entry(key).or_insert(place);
            }
            let found_all = places.len() == wanted.len();
            complete.store(found_all, Ordering::Relaxed);
            Ok(())
        })?;

        let places = places.into_inner().unwrap();
        Ok(places)
    }

    /// The blobs of one request's worth of places, as `batches` groups them.
    pub fn fetch(&self, run: &[Place]) -> Result<Vec<Vec<u8>>> {
        let mut blobs: Vec<Vec<u8>> = Vec::with_capacity(run.len());
        let Some(archive) = &run[0].archive else {
            for place in run {
                let name = hex(&place.key);
                let blob = self.cdn.get("data", &name, None)?;
                blobs.push(blob);
            }
            return Ok(blobs);
        };

        let start = run[0].offset;
        let end = run.iter().map(|p| p.offset + p.size).max().unwrap_or(start);
        let size = end - start;
        let data = self.cdn.get("data", archive, Some((start, size)))?;
        for place in run {
            let blob_start = (place.offset - start) as usize;
            let blob_end = blob_start + place.size as usize;
            let blob = data[blob_start..blob_end].to_vec();
            blobs.push(blob);
        }
        Ok(blobs)
    }

    /// The packed contents of the files, kept in the cache from then on.
    pub fn cached_blobs(&self, files: &[&File]) -> Result<HashMap<Key, Vec<u8>>> {
        let mut blobs: HashMap<Key, Vec<u8>> = HashMap::new();
        let mut missing: HashSet<Key> = HashSet::new();
        for file in files {
            let name = hex(&file.key);
            let path = self.cdn.cached_path(&name);
            match fs::read(path) {
                Ok(blob) => {
                    blobs.insert(file.key, blob);
                }
                Err(_) => {
                    missing.insert(file.key);
                }
            }
        }
        if missing.is_empty() {
            return Ok(blobs);
        }

        let places = self.locate(&missing)?;
        let runs = Self::batches(places.into_values().collect());
        for run in runs {
            let fetched = self.fetch(&run)?;
            for (place, blob) in run.iter().zip(fetched) {
                Blte::new(&blob).verify(&place.key)?;
                let key = File::short_key(&place.key)?;
                let name = hex(&key);
                let path = self.cdn.cached_path(&name);
                write_whole(&path, &blob)?;
                blobs.insert(key, blob);
            }
        }
        Ok(blobs)
    }

    /// What each request takes: a loose object, or a run of close neighbours in one archive.
    pub fn batches(mut places: Vec<Place>) -> Vec<Vec<Place>> {
        places.sort_by(|a, b| (&a.archive, a.offset).cmp(&(&b.archive, b.offset)));
        let mut runs: Vec<Vec<Place>> = Vec::new();
        for place in places {
            if let Some(run) = runs.last_mut() {
                if Self::joins(run, &place) {
                    run.push(place);
                    continue;
                }
            }
            runs.push(vec![place]);
        }
        runs
    }

    /// Whether the place is near enough to the run before it to share its request.
    fn joins(run: &[Place], place: &Place) -> bool {
        let first = &run[0];
        let last = &run[run.len() - 1];
        let same_archive = place.archive.is_some() && place.archive == first.archive;
        if !same_archive {
            return false;
        }
        let last_end = last.offset + last.size;
        let merged_size = place.offset + place.size - first.offset;
        place.offset <= last_end + MERGE_GAP && merged_size <= MERGE_MAX
    }

    /// The wanted blobs that one index has.
    fn search_index(&self, name: &str, loose: bool, wanted: &HashSet<Key>) -> Result<Vec<(Key, Place)>> {
        let index_name = format!("{name}.index");
        let data = self.cdn.cached("data", &index_name)?;
        let mut hits: Vec<(Key, Place)> = Vec::new();
        let read = Self::index_entries(&data, |key, size, offset| {
            let short = File::short_key(&key).expect("a key is longer than its start");
            if wanted.contains(&short) {
                let archive = if loose { None } else { Some(name.to_string()) };
                let place = Place {
                    key,
                    archive,
                    offset,
                    size,
                };
                hits.push((short, place));
            }
        });
        read.context(index_name)?;
        Ok(hits)
    }

    /// Calls `found` with (key, size, offset) for each entry of an archive index: pages of entries, then a footer.
    fn index_entries(data: &[u8], mut found: impl FnMut([u8; 16], u64, u64)) -> Result<()> {
        let footer_start = data.len().checked_sub(FOOTER).context("archive index too short")?;
        let footer = &data[footer_start..];
        let page_size = footer[11] as usize * 1024;
        let offset_bytes = footer[12] as usize;
        let size_bytes = footer[13] as usize;
        let key_bytes = footer[14] as usize;
        let known = page_size > 0 && matches!(offset_bytes, 0 | 4) && size_bytes == 4 && key_bytes == 16;
        ensure!(known, "archive index of an unknown layout");

        let count_bytes: [u8; 4] = footer[16..20].try_into()?;
        let mut left = u32::from_le_bytes(count_bytes) as usize;
        let entry_size = key_bytes + size_bytes + offset_bytes;
        for page in data.chunks(page_size) {
            let fits = page.len() / entry_size;
            let count = left.min(fits);
            for row in page.chunks_exact(entry_size).take(count) {
                let key: [u8; 16] = row[..16].try_into()?;
                let size = Self::big_endian(&row[16..20]);
                let offset = Self::big_endian(&row[20..]);
                found(key, size, offset);
            }
            left -= count;
            if left == 0 {
                return Ok(());
            }
        }
        bail!("archive index cut short")
    }

    fn big_endian(bytes: &[u8]) -> u64 {
        let mut number = 0;
        for &byte in bytes {
            number = number << 8 | u64::from(byte);
        }
        number
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An index of `count` entries, each page padded to 4 KB.
    fn index(count: u32, offset_bytes: u8) -> Vec<u8> {
        let entry = 20 + offset_bytes as usize;
        let mut data = Vec::new();
        for i in 0..count {
            if 4096 - data.len() % 4096 < entry {
                data.resize(data.len().next_multiple_of(4096), 0);
            }
            data.extend([i as u8 + 1; 16]);
            data.extend((i + 100).to_be_bytes());
            data.extend(&(i * 1000).to_be_bytes()[..offset_bytes as usize]);
        }
        data.resize(data.len().next_multiple_of(4096), 0);
        data.extend([0; 11]);
        data.extend([4, offset_bytes, 4, 16, 8]);
        data.extend(count.to_le_bytes());
        data.extend([0; 8]);
        data
    }

    #[test]
    fn index_entries_are_read_across_pages() {
        for (offset_bytes, last_offset) in [(4, 199_000), (0, 0)] {
            let mut rows = Vec::new();
            Archives::index_entries(&index(200, offset_bytes), |key, size, offset| {
                rows.push((key, size, offset))
            })
            .unwrap();
            assert_eq!(rows.len(), 200);
            assert_eq!(rows[199], ([200; 16], 299, last_offset));
        }
        assert!(Archives::index_entries(&[0; 10], |_, _, _| ()).is_err());
    }

    #[test]
    fn close_neighbours_share_a_request() {
        let place = |archive: Option<&str>, offset, size| Place {
            key: [0; 16],
            archive: archive.map(Into::into),
            offset,
            size,
        };
        let far = 200 + MERGE_GAP + 1;
        let runs = Archives::batches(vec![
            place(Some("a"), far, 10),
            place(Some("a"), 100, 100),
            place(Some("b"), 200, 10),
            place(None, 0, 5),
            place(Some("a"), 0, 100),
            place(None, 0, 6),
            place(Some("b"), 300, MERGE_MAX),
        ]);
        let shape: Vec<Vec<u64>> = runs.iter().map(|run| run.iter().map(|p| p.size).collect()).collect();
        assert_eq!(
            shape,
            [vec![5], vec![6], vec![100, 100], vec![10], vec![10], vec![MERGE_MAX]]
        );
    }
}
