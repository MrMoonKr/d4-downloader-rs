//! Downloading a set of files.

use std::collections::{BTreeMap, HashMap};
use std::path::Path;
use std::sync::Mutex;

use anyhow::{ensure, Result};
use cascette_crypto::TactKeyStore;

use crate::archives::{Archives, Place};
use crate::blte::Blte;
use crate::file::{File, Key, KEY};
use crate::tally::Tally;
use crate::util::{parallel, write_whole};

/// Key name -> files left out for want of it.
pub type Locked = BTreeMap<u64, usize>;

pub struct Download<'a> {
    archives: &'a Archives<'a>,
    out: &'a Path,
    keys: &'a TactKeyStore,
    /// The files made of each blob.
    targets: HashMap<Key, Vec<&'a File>>,
    /// How many files are asked for.
    count: usize,
    /// Bytes to receive.
    total: u64,
    state: Mutex<(Tally, Locked)>,
}

impl<'a> Download<'a> {
    /// Downloads the files whose blobs have a place into `out`, over `jobs` threads.
    pub fn run(
        archives: &'a Archives<'a>,
        mut places: HashMap<Key, Place>,
        files: &'a [File],
        out: &'a Path,
        keys: &'a TactKeyStore,
        jobs: usize,
    ) -> Result<(Tally, Locked)> {
        let mut tally = Tally::new();
        let mut targets: HashMap<Key, Vec<&File>> = HashMap::new();
        for file in files {
            if places.contains_key(&file.key) {
                targets.entry(file.key).or_default().push(file);
            } else {
                tally.failed.push(format!("{}: in no index", file.path));
            }
        }
        places.retain(|key, _| targets.contains_key(key));
        let total: u64 = places.values().map(|p| p.size).sum();
        let runs = Archives::batches(places.into_values().collect());

        let count = files.len();
        let state = Mutex::new((tally, Locked::new()));
        let download = Self {
            archives,
            out,
            keys,
            targets,
            count,
            total,
            state,
        };
        parallel(jobs, &runs, |run| {
            download.save_run(run);
            Ok(())
        })?;

        let state = download.state.into_inner().unwrap();
        Ok(state)
    }

    /// Saves the files of one request. What fails is told in the tally, and the rest goes on.
    fn save_run(&self, run: &[Place]) {
        let fetched = self.archives.fetch(run);
        match fetched {
            Ok(blobs) => {
                for (place, blob) in run.iter().zip(&blobs) {
                    self.save_blob(place, blob);
                }
            }
            Err(e) => {
                let mut lost: Vec<String> = Vec::new();
                for place in run {
                    for file in self.files_of(place) {
                        lost.push(format!("{}: {e:#}", file.path));
                    }
                }
                let mut state = self.state.lock().unwrap();
                state.0.failed.extend(lost);
            }
        }
    }

    /// Saves every file made of the blob.
    fn save_blob(&self, place: &Place, blob: &[u8]) {
        let files = self.files_of(place);
        let mut written = 0;
        let mut failed: Vec<String> = Vec::new();
        let mut missing_key: Option<u64> = None;

        let opened = Blte::new(blob).open(&place.key, self.keys);
        match opened {
            Ok(data) => {
                for file in files {
                    let saved = self.save_file(file, &data);
                    match saved {
                        Ok(()) => written += 1,
                        Err(e) => failed.push(format!("{}: {e:#}", file.path)),
                    }
                }
            }
            Err(e) => {
                missing_key = Blte::missing_key(&e);
                if missing_key.is_none() {
                    for file in files {
                        failed.push(format!("{}: {e:#}", file.path));
                    }
                }
            }
        }

        let mut state = self.state.lock().unwrap();
        let (tally, locked) = &mut *state;
        tally.files += written;
        tally.received += blob.len() as u64;
        tally.failed.extend(failed);
        if let Some(key) = missing_key {
            *locked.entry(key).or_default() += files.len();
        }
        tally.report(self.count, self.total);
    }

    fn save_file(&self, file: &File, data: &[u8]) -> Result<()> {
        let size = data.len() as u64;
        ensure!(size == file.size, "{size} bytes, expected {}", file.size);
        let path = self.out.join(&file.path);
        write_whole(&path, data)
    }

    fn files_of(&self, place: &Place) -> &[&'a File] {
        let short_key = &place.key[..KEY];
        &self.targets[short_key]
    }
}
