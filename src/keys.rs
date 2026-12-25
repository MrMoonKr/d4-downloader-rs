//! Decryption keys, from a text file. The store is cascette's own type, so these are plain functions.

use std::fs;
use std::path::Path;

use anyhow::{ensure, Context, Result};
use cascette_crypto::{TactKey, TactKeyStore};

/// The keys of a file; none without one.
pub fn load_keys(path: Option<&Path>) -> Result<TactKeyStore> {
    let Some(path) = path else {
        return Ok(TactKeyStore::empty());
    };
    let text = fs::read_to_string(path).with_context(|| path.display().to_string())?;
    let keys = read_keys(&text);
    ensure!(!keys.is_empty(), "no keys in {}", path.display());
    Ok(keys)
}

/// Lines of "<key name> <key>" in hex. The name is taken as this tool prints it and the game's own
/// base/EncryptedNameDict-0x<name>.dat have it, or with its bytes the other way round, as some lists do.
pub fn read_keys(text: &str) -> TactKeyStore {
    let mut keys = TactKeyStore::empty();
    keys.load_from_txt(text);
    let listed: Vec<_> = keys.iter().collect();
    for key in listed {
        let swapped_id = key.id.swap_bytes();
        let swapped_key = TactKey::new(swapped_id, key.key);
        keys.add(swapped_key);
    }
    keys
}
