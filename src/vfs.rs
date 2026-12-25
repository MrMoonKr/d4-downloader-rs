//! The game's file tree, from the VFS manifests a build names.
//!
//! The header and entries are read by cascette. Its path table is not used: it puts a "/" between any two pieces
//! of a name, so CoreTOC.dat comes out as Co/reTOC/.dat.

use std::collections::{HashMap, HashSet};
use std::io::Cursor;

use anyhow::{bail, ensure, Context, Result};
use binrw::BinRead;
use cascette_crypto::TactKeyStore;
use cascette_formats::tvfs::{ContainerFileTable, TvfsHeader, VfsTable};

use crate::blte::Blte;
use crate::cdn::{Cdn, CdnConfig};
use crate::file::{File, Key, KEY};
use crate::util::unhex;

/// In a path table, comes before a value in place of the length of a name.
const VALUE_MARK: u8 = 0xFF;
/// Set in a value that is the length of a folder.
const FOLDER_BIT: u32 = 0x8000_0000;

pub struct Vfs<'a> {
    cdn: &'a Cdn,
    /// The whole key, in hex, of every manifest of the build.
    manifests: HashMap<Key, String>,
    /// What the manifests read so far hold.
    files: Vec<File>,
}

impl<'a> Vfs<'a> {
    /// Every file of the build.
    pub fn load_files(cdn: &'a Cdn, build: &CdnConfig) -> Result<Vec<File>> {
        let manifests = Self::manifest_keys(build)?;
        let mut vfs = Self {
            cdn,
            manifests,
            files: Vec::new(),
        };
        let root = build.get("vfs-root").and_then(|v| v.get(1));
        let root_key = root.context("the build has no vfs-root")?;
        vfs.load_manifest(root_key, "")?;
        vfs.rename_clashes();
        Ok(vfs.files)
    }

    /// Adds the files of a manifest, and of those within it, under `folder`.
    fn load_manifest(&mut self, key: &str, folder: &str) -> Result<()> {
        let blob = self.cdn.cached("data", key)?;
        let key_bytes = unhex(key)?;
        let no_keys = TactKeyStore::empty();
        let data = Blte::new(&blob).open(&key_bytes, &no_keys)?;
        let files = Self::parse(&data, folder)?;
        for file in files {
            let nested = self.manifests.get(&file.key).cloned();
            match nested {
                Some(nested_key) => {
                    let nested_folder = format!("{}/", file.path);
                    self.load_manifest(&nested_key, &nested_folder)?;
                }
                None => self.files.push(file),
            }
        }
        Ok(())
    }

    /// The root holds both a file "Base" and a folder "base", which Windows cannot tell apart.
    fn rename_clashes(&mut self) {
        let mut folders: HashSet<String> = HashSet::new();
        for file in &self.files {
            if let Some((folder, _)) = file.path.split_once('/') {
                folders.insert(folder.to_lowercase());
            }
        }
        for file in &mut self.files {
            let lower_path = file.path.to_lowercase();
            if folders.contains(&lower_path) {
                file.path += ".bin";
            }
        }
    }

    /// The manifests a build names, as vfs-root, vfs-1, vfs-2 and so on.
    fn manifest_keys(build: &CdnConfig) -> Result<HashMap<Key, String>> {
        let mut manifests: HashMap<Key, String> = HashMap::new();
        for (name, value) in build {
            let Some(suffix) = name.strip_prefix("vfs-") else {
                continue;
            };
            let is_number = suffix.bytes().all(|b| b.is_ascii_digit());
            if suffix == "root" || is_number {
                let key = value.get(1).with_context(|| format!("{name} has no key"))?;
                let key_bytes = unhex(key)?;
                let short = File::short_key(&key_bytes)?;
                manifests.insert(short, key.clone());
            }
        }
        Ok(manifests)
    }

    fn parse(data: &[u8], folder: &str) -> Result<Vec<File>> {
        let mut reader = Cursor::new(data);
        let head = TvfsHeader::read(&mut reader)?;
        head.validate()?;
        let key_size = head.ekey_size as usize;
        ensure!(key_size == KEY, "VFS keys are {key_size} bytes, expected {KEY}");

        let entries = Self::table(data, head.vfs_table_offset, head.vfs_table_size)?;
        let blobs = Self::table(data, head.cft_table_offset, head.cft_table_size)?;
        let path_table = Self::table(data, head.path_table_offset, head.path_table_size)?;
        let mut paths: Vec<(String, u32)> = Vec::new();
        Self::read_paths(path_table, b"", &mut paths)?;

        let mut files: Vec<File> = Vec::with_capacity(paths.len());
        for (path, offset) in paths {
            let entry = VfsTable::read_entry_at(entries, offset as usize, &head)?;
            let [span] = entry.spans.as_slice() else {
                // No file of the game is split over several blobs today.
                bail!(
                    "{path}: made of {} spans, which this tool cannot join",
                    entry.spans.len()
                );
            };
            let blob_offset = span.cft_offset as usize;
            let blob = ContainerFileTable::read_entry_at(blobs, blob_offset, &head)?;
            let relative_path = path.replace('\\', "/");
            let full_path = format!("{folder}{relative_path}");
            let key = File::short_key(&blob.ekey)?;
            let file = File {
                path: full_path,
                key,
                size: span.span_length.into(),
                packed: blob.encoded_size.into(),
            };
            files.push(file);
        }
        Ok(files)
    }

    fn table(data: &[u8], offset: u32, size: u32) -> Result<&[u8]> {
        let start = offset as usize;
        let end = start + size as usize;
        data.get(start..end).context("VFS table out of bounds")
    }

    /// (path, offset in the VFS table) for every file of a path table.
    ///
    /// A path is spelled over several nodes that share beginnings. A 0 byte before or after a piece of name is a "/",
    /// as is a piece followed by another with no value between; otherwise pieces join with nothing.
    fn read_paths(table: &[u8], prefix: &[u8], out: &mut Vec<(String, u32)>) -> Result<()> {
        let mut path = prefix.to_vec();
        let mut pos = 0;
        while pos < table.len() {
            if table[pos] == 0 {
                path.push(b'/');
                pos += 1;
            }

            let length = table.get(pos).copied();
            if let Some(length) = length.filter(|&n| n != VALUE_MARK) {
                let start = pos + 1;
                let end = start + length as usize;
                let piece = table.get(start..end).context("path table cut short")?;
                path.extend(piece);
                pos = end;
            }

            if table.get(pos) == Some(&0) {
                path.push(b'/');
                pos += 1;
            }

            let Some(&next) = table.get(pos) else {
                break;
            };
            if next != VALUE_MARK {
                if path.last() != Some(&b'/') {
                    path.push(b'/');
                }
                continue;
            }

            let value_slice = table.get(pos + 1..pos + 5).context("path table cut short")?;
            let value_bytes: [u8; 4] = value_slice.try_into()?;
            let value = u32::from_be_bytes(value_bytes);
            pos += 5;
            if value & FOLDER_BIT != 0 {
                // The length counts the value itself.
                let length = (value & !FOLDER_BIT) as usize;
                let size = length.checked_sub(4).context("folder length too small")?;
                let end = pos + size;
                let children = table.get(pos..end).context("path table cut short")?;
                Self::read_paths(children, &path, out)?;
                pos = end;
            } else {
                let text = String::from_utf8_lossy(&path).into_owned();
                out.push((text, value));
            }
            path.truncate(prefix.len());
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn piece(name: &str) -> Vec<u8> {
        [&[name.len() as u8], name.as_bytes()].concat()
    }

    fn leaf(name: &str, value: u32) -> Vec<u8> {
        [piece(name), vec![0xFF], value.to_be_bytes().to_vec()].concat()
    }

    fn node(name: &[u8], children: &[Vec<u8>]) -> Vec<u8> {
        let children = children.concat();
        let value = 0x8000_0000 | (children.len() as u32 + 4);
        [name, &[0xFF], &value.to_be_bytes(), &children].concat()
    }

    fn paths(table: &[u8]) -> Vec<(String, u32)> {
        let mut out = Vec::new();
        Vfs::read_paths(table, b"", &mut out).unwrap();
        out
    }

    #[test]
    fn pieces_of_a_name_join_and_only_separators_make_folders() {
        let toc = node(
            &piece("Co"),
            &[
                leaf("mplex.dat", 1),
                node(&piece("reTOC"), &[leaf(".dat", 2), leaf("Map.dat", 3)]),
            ],
        );
        let meta = node(&[piece("meta"), vec![0]].concat(), &[leaf("10", 4), leaf("20", 5)]);
        // Two pieces with no value between are folder and file, though no 0 byte says so.
        let child = [piece("child"), leaf("7-0", 6)].concat();
        let expected = [
            ("Complex.dat", 1),
            ("CoreTOC.dat", 2),
            ("CoreTOCMap.dat", 3),
            ("meta/10", 4),
            ("meta/20", 5),
            ("child/7-0", 6),
        ];
        assert_eq!(
            paths(&node(&[], &[toc, meta, child])),
            expected.map(|(p, v)| (p.to_string(), v))
        );
    }

    #[test]
    fn a_cut_path_table_is_an_error() {
        let whole = leaf("abc", 1);
        assert!(Vfs::read_paths(&whole[..whole.len() - 1], b"", &mut Vec::new()).is_err());
        assert!(Vfs::read_paths(&whole[..2], b"", &mut Vec::new()).is_err());
    }
}
