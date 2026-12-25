//! What the game's own tables tell of its assets: names, types, and which assets use the data of another.

use std::collections::HashMap;

use anyhow::{ensure, Context, Result};
use cascette_crypto::TactKeyStore;

use crate::archives::Archives;
use crate::blte::Blte;
use crate::file::File;

const TOC: &str = "base/CoreTOC.dat";
const SHARED: &str = "base/CoreTOCSharedPayloadsMapping.dat";

/// What each table starts with.
const TOC_MAGIC: u32 = 0xBCDE_6611;
const DICT_MAGIC: u32 = 0xABCD_4567;
const SHARED_MAGIC: u32 = 0xABBA_0003;

#[derive(Clone, Debug, PartialEq)]
pub struct Asset {
    /// The number of its type.
    pub group: u32,
    /// Empty when the name is encrypted and its key is not known.
    pub name: String,
}

/// A path the game does not have, for an asset that uses the data of another.
#[derive(Clone, Debug)]
pub struct Shared {
    /// As if the asset had the file itself.
    pub file: File,
    /// The path that holds the data.
    pub source: String,
}

/// (SNO id, number of the child).
type Child = (u32, u32);

#[derive(Clone, Debug, Default)]
pub struct Names {
    /// By SNO id.
    pub assets: HashMap<u32, Asset>,
    /// (asset with no payload of its own, the asset whose payload it uses)
    pub(crate) payloads: Vec<(u32, u32)>,
    /// The same of children.
    pub(crate) children: Vec<(Child, Child)>,
}

impl Names {
    /// Reads the tables among the files of a build. Encrypted names are read with the keys given.
    pub(crate) fn load(archives: &Archives, files: &[File], keys: &TactKeyStore) -> Result<Self> {
        let mut tables: Vec<&File> = Vec::new();
        for file in files {
            let is_table = file.path == TOC || file.path == SHARED || Self::is_open_dict(&file.path, keys);
            if is_table {
                tables.push(file);
            }
        }
        let blobs = archives.cached_blobs(&tables)?;
        let read = |file: &File| -> Result<Vec<u8>> {
            let blob = blobs.get(&file.key).context("in no index")?;
            let data = Blte::new(blob).unpack(keys)?;
            Ok(data)
        };

        let toc = tables.iter().find(|f| f.path == TOC);
        let toc = toc.context("the build has no CoreTOC.dat")?;
        let toc_data = read(toc)?;
        let mut names = Self::default();
        names.add_core_toc(&toc_data)?;

        for file in tables {
            if file.path == TOC {
                continue;
            }
            let data = read(file);
            if file.path == SHARED {
                let done = data.and_then(|data| names.add_shared(&data));
                done.with_context(|| file.path.clone())?;
                continue;
            }
            // A key that is wrong must not keep the other names from being read.
            let done = data.and_then(|data| names.add_encrypted_names(&data));
            if let Err(e) = done {
                eprintln!("{} left out: {e:#}", file.path);
            }
        }
        Ok(names)
    }

    /// The asset a path belongs to.
    pub fn asset(&self, path: &str) -> Option<&Asset> {
        let (_, id) = Self::sno(path)?;
        self.assets.get(&id)
    }

    /// The name of the asset a path belongs to; empty when there is none.
    pub fn sno_name(&self, path: &str) -> &str {
        let asset = self.asset(path);
        asset.map_or("", |a| a.name.as_str())
    }

    /// The files of assets that use the data of another, where the game has no such file itself.
    pub(crate) fn shared_files(&self, files: &[File]) -> Vec<Shared> {
        let mut by_path: HashMap<&str, &File> = HashMap::with_capacity(files.len());
        for file in files {
            by_path.insert(&file.path, file);
        }

        let mut shared: Vec<Shared> = Vec::new();
        for (id, from) in &self.payloads {
            for kind in ["payload", "paylow"] {
                let path = format!("base/{kind}/{id}");
                let source = format!("base/{kind}/{from}");
                shared.extend(Self::shared_file(&by_path, path, source));
            }
        }
        for ((id, number), (from, from_number)) in &self.children {
            let path = format!("base/child/{id}-{number}");
            let source = format!("base/child/{from}-{from_number}");
            shared.extend(Self::shared_file(&by_path, path, source));
        }
        shared
    }

    /// ("meta", id) of ".../meta/<id>", ("child", id) of ".../child/<id>-<n>" and the like.
    pub(crate) fn sno(path: &str) -> Option<(&str, u32)> {
        let (folders, file) = path.rsplit_once('/')?;
        let folder = folders.rsplit('/').next()?;
        if !matches!(folder, "meta" | "payload" | "paylow" | "child") {
            return None;
        }
        let id_text = file.split('-').next()?;
        let id: u32 = id_text.parse().ok()?;
        Some((folder, id))
    }

    /// Reads CoreTOC.dat. No id is used in two groups.
    fn add_core_toc(&mut self, data: &[u8]) -> Result<()> {
        let int = |at: usize| Self::int(data, at).context("CoreTOC.dat");
        let magic = int(0)?;
        ensure!(
            magic == TOC_MAGIC,
            "CoreTOC.dat starts with {magic:#x}, a layout this tool does not know"
        );
        let groups = int(4)? as usize;
        let counts_start = 8;
        let offsets_start = counts_start + 4 * groups;
        // Two more arrays of a number for each group, and one more number, are not read.
        let base = counts_start + 16 * groups + 4;
        for group in 0..groups {
            let count = int(counts_start + 4 * group)? as usize;
            let offset = int(offsets_start + 4 * group)? as usize;
            let rows_start = base + offset;
            let texts_start = rows_start + 12 * count;
            for row in (rows_start..texts_start).step_by(12) {
                let id = int(row + 4)?;
                let text_offset = int(row + 8)? as usize;
                let text_start = texts_start + text_offset;
                let text_data = data.get(text_start..).context("CoreTOC.dat cut short")?;
                let text = Self::text_until_0(text_data);
                let name = text.trim_end().to_string();
                let asset = Asset {
                    group: group as u32,
                    name,
                };
                self.assets.insert(id, asset);
            }
        }
        Ok(())
    }

    /// Names what CoreTOC.dat leaves blank, from an EncryptedNameDict: a count, (type, id) of each, then the names.
    fn add_encrypted_names(&mut self, data: &[u8]) -> Result<()> {
        let magic = Self::int(data, 0)?;
        ensure!(
            magic == DICT_MAGIC,
            "starts with {magic:#x}, a layout this tool does not know"
        );
        let count = Self::int(data, 4)? as usize;
        let texts_start = 8 + 8 * count;
        let texts_data = data.get(texts_start..).context("cut short")?;
        let mut texts = texts_data.split(|&b| b == 0);
        for at in (8..).step_by(8).take(count) {
            let group = Self::int(data, at)?;
            let id = Self::int(data, at + 4)?;
            let text = texts.next().context("cut short")?;
            let name = String::from_utf8_lossy(text).into_owned();
            let Some(asset) = self.assets.get_mut(&id) else {
                continue;
            };
            if asset.group == group && asset.name.is_empty() {
                asset.name = name;
            }
        }
        Ok(())
    }

    /// Reads CoreTOCSharedPayloadsMapping.dat: a count and pairs of ids, then a count and pairs of children.
    fn add_shared(&mut self, data: &[u8]) -> Result<()> {
        let magic = Self::int(data, 0)?;
        ensure!(
            magic == SHARED_MAGIC,
            "starts with {magic:#x}, a layout this tool does not know"
        );
        let payload_count = Self::int(data, 4)? as usize;
        for at in (8..).step_by(8).take(payload_count) {
            let payload = Self::int_pair(data, at)?;
            self.payloads.push(payload);
        }

        let children_start = 8 + 8 * payload_count;
        let child_count = Self::int(data, children_start)? as usize;
        for at in (children_start + 4..).step_by(16).take(child_count) {
            let child: Child = Self::int_pair(data, at)?;
            let from: Child = Self::int_pair(data, at + 8)?;
            self.children.push((child, from));
        }
        Ok(())
    }

    /// The file at `source` under the other path; None without a source, or when the game has the path itself.
    fn shared_file(by_path: &HashMap<&str, &File>, path: String, source: String) -> Option<Shared> {
        let source_file = *by_path.get(source.as_str())?;
        if by_path.contains_key(path.as_str()) {
            return None;
        }
        let file = File {
            path,
            ..source_file.clone()
        };
        Some(Shared { file, source })
    }

    /// Whether the path is of an EncryptedNameDict that one of the keys opens.
    fn is_open_dict(path: &str, keys: &TactKeyStore) -> bool {
        let Some(key_name) = Self::dict_key(path) else {
            return false;
        };
        keys.get(key_name).is_some()
    }

    /// The key name in "base/EncryptedNameDict-0x<key name>.dat".
    fn dict_key(path: &str) -> Option<u64> {
        let rest = path.strip_prefix("base/EncryptedNameDict-0x")?;
        let digits = rest.strip_suffix(".dat")?;
        let key_name = u64::from_str_radix(digits, 16).ok()?;
        Some(key_name)
    }

    fn int(data: &[u8], at: usize) -> Result<u32> {
        let slice = data.get(at..at + 4).context("cut short")?;
        let bytes: [u8; 4] = slice.try_into()?;
        Ok(u32::from_le_bytes(bytes))
    }

    fn int_pair(data: &[u8], at: usize) -> Result<(u32, u32)> {
        let first = Self::int(data, at)?;
        let second = Self::int(data, at + 4)?;
        Ok((first, second))
    }

    fn text_until_0(data: &[u8]) -> String {
        let text = data.split(|&b| b == 0).next().unwrap_or_default();
        String::from_utf8_lossy(text).into_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ints(v: &[u32]) -> Vec<u8> {
        v.iter().flat_map(|n| n.to_le_bytes()).collect()
    }

    fn asset(group: u32, name: &str) -> Asset {
        Asset {
            group,
            name: name.into(),
        }
    }

    #[test]
    fn core_toc_names_ids() {
        // Two groups: counts, offsets, two arrays not read, one more number, then each group's rows and text.
        let head = ints(&[0xBCDE_6611, 2, 2, 1, 0, 28, 0, 0, 0, 0, 0]);
        let first = [ints(&[0, 36, 0, 0, 86, 2]), b"A\0 \0".to_vec()].concat();
        let second = [ints(&[1, 99, 0]), b"Name\0".to_vec()].concat();
        let mut names = Names::default();
        names.add_core_toc(&[head, first, second].concat()).unwrap();
        assert_eq!(
            names.assets,
            HashMap::from([(36, asset(0, "A")), (86, asset(0, "")), (99, asset(1, "Name"))])
        );
        assert!(Names::default().add_core_toc(&ints(&[1, 2])).is_err());

        // Only blanks are filled, and only by the same type.
        let dict = [ints(&[0xABCD_4567, 3, 0, 36, 0, 86, 5, 99]), b"X\0Secret\0Y\0".to_vec()].concat();
        names.add_encrypted_names(&dict).unwrap();
        assert_eq!(
            names.assets,
            HashMap::from([(36, asset(0, "A")), (86, asset(0, "Secret")), (99, asset(1, "Name"))])
        );
        assert!(names.add_encrypted_names(&ints(&[1, 0])).is_err());
        assert!(names.add_encrypted_names(&ints(&[0xABCD_4567, 9])).is_err());
        assert_eq!(Names::dict_key("base/EncryptedNameDict-0x00ab.dat"), Some(0xAB));
    }

    #[test]
    fn a_path_leads_to_the_name() {
        let names = Names {
            assets: HashMap::from([(7, asset(44, "Tex"))]),
            ..Names::default()
        };
        assert_eq!(names.sno_name("koKR_Speech/child/7-12"), "Tex");
        assert_eq!(names.sno_name("base/other/7"), "");
    }

    #[test]
    fn assets_that_share_data_get_the_file_of_the_other() {
        let mut names = Names::default();
        names
            .add_shared(&ints(&[0xABBA_0003, 2, 1, 7, 2, 8, 1, 1, 5, 7, 3]))
            .unwrap();
        let file = |path: &str| File {
            path: path.into(),
            key: [0; 9],
            size: 1,
            packed: 1,
        };
        let files = [
            "base/payload/7",
            "base/payload/8",
            "base/paylow/7",
            "base/child/7-3",
            "base/payload/2",
        ]
        .map(file);
        let shared: Vec<_> = names
            .shared_files(&files)
            .into_iter()
            .map(|s| (s.file.path, s.source))
            .collect();
        // 2 has a payload of its own.
        let expected = [
            ("base/payload/1", "base/payload/7"),
            ("base/paylow/1", "base/paylow/7"),
            ("base/child/1-5", "base/child/7-3"),
        ];
        assert_eq!(shared, expected.map(|(a, b)| (a.to_string(), b.to_string())));
        assert!(names.add_shared(&ints(&[0xABBA_0003, 2, 1])).is_err());
    }
}
