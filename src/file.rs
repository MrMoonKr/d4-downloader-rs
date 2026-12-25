//! A file of the game, and the key its data goes by.

use std::collections::HashMap;

use anyhow::{Context, Result};

/// The VFS names a blob by the first 9 bytes of its 16-byte key.
pub const KEY: usize = 9;
pub type Key = [u8; KEY];

/// A file of the game.
#[derive(Clone, Debug)]
pub struct File {
    pub path: String,
    pub key: Key,
    /// Decompressed.
    pub size: u64,
    /// On the CDN.
    pub packed: u64,
}

impl File {
    /// The start of a whole key, by which the VFS names a blob.
    pub(crate) fn short_key(key: &[u8]) -> Result<Key> {
        let start = key.get(..KEY).context("key too short")?;
        let short: Key = start.try_into()?;
        Ok(short)
    }

    /// What the files take on disk.
    pub(crate) fn total_size(files: &[File]) -> u64 {
        files.iter().map(|f| f.size).sum()
    }

    /// What the files take to download, a blob shared by several counted once.
    pub(crate) fn total_packed(files: &[File]) -> u64 {
        let mut packed_by_key: HashMap<Key, u64> = HashMap::new();
        for file in files {
            packed_by_key.insert(file.key, file.packed);
        }
        packed_by_key.values().sum()
    }
}
