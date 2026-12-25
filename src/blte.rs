//! Blobs: checked against their key, decompressed and decrypted by cascette.

use anyhow::{anyhow, ensure, Context, Result};
use cascette_crypto::{EncodingKey, TactKeyStore};
use cascette_formats::blte::BlteFile;
use cascette_formats::CascFormat;

use crate::util::hex;

/// A blob as the CDN holds it.
pub struct Blte<'a> {
    blob: &'a [u8],
}

impl<'a> Blte<'a> {
    pub fn new(blob: &'a [u8]) -> Self {
        Self { blob }
    }

    /// The contents, once the blob is checked against its key.
    pub fn open(&self, key: &[u8], keys: &TactKeyStore) -> Result<Vec<u8>> {
        self.verify(key)?;
        let data = self.unpack(keys)?;
        Ok(data)
    }

    /// A blob's key is the MD5 of its BLTE header, which holds the MD5 of every chunk (cascette checks those);
    /// with no header, the MD5 of all of it.
    pub fn verify(&self, key: &[u8]) -> Result<()> {
        let blob = self.blob;
        ensure!(blob.len() >= 8 && &blob[..4] == b"BLTE", "{}: not BLTE", hex(key));

        let size_bytes: [u8; 4] = blob[4..8].try_into()?;
        let header_size = u32::from_be_bytes(size_bytes) as usize;
        let hashed = if header_size == 0 {
            blob
        } else {
            blob.get(..header_size).context("BLTE header cut short")?
        };

        let actual_key = EncodingKey::from_data(hashed);
        let matches = actual_key.as_bytes().starts_with(key);
        ensure!(matches, "{}: checksum does not match", hex(key));
        Ok(())
    }

    pub fn unpack(&self, keys: &TactKeyStore) -> Result<Vec<u8>> {
        let file = BlteFile::parse(self.blob).map_err(|e| anyhow!("{e}"))?;
        let data = file.decompress_with_keys(keys)?;
        Ok(data)
    }

    /// The name of the key a blob could not be opened for want of. cascette tells it only in the message.
    pub fn missing_key(error: &anyhow::Error) -> Option<u64> {
        let message = error.to_string().to_lowercase();
        let (_, name) = message.split_once("key not found: ")?;
        let digits = name.trim_start_matches("0x");
        let key_name = u64::from_str_radix(digits, 16).ok()?;
        Some(key_name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::keys::read_keys;
    use cascette_formats::blte::{encrypt_chunk_with_key, ChunkData, CompressionMode, EncryptionSpec};

    #[test]
    fn a_damaged_blob_is_caught() {
        let chunks = vec![ChunkData::new(b"some data ".repeat(50), CompressionMode::ZLib).unwrap()];
        let blob = BlteFile::multi_chunk(chunks).unwrap().build().unwrap();
        let header = u32::from_be_bytes(blob[4..8].try_into().unwrap()) as usize;
        let key = *EncodingKey::from_data(&blob[..header]).as_bytes();
        let read = |blob: &[u8]| Blte::new(blob).open(&key, &TactKeyStore::empty());
        assert_eq!(read(&blob).unwrap(), b"some data ".repeat(50));
        for at in [header - 1, blob.len() - 1] {
            let mut bad = blob.clone();
            bad[at] ^= 1;
            assert!(read(&bad).is_err(), "byte {at}");
        }
    }

    #[test]
    fn an_encrypted_blob_opens_with_its_key_and_names_the_key_without() {
        let (id, key) = (0x0123_4567_89AB_CDEF, [7; 16]);
        let inner = [b"N".as_slice(), b"secret"].concat();
        let sealed = encrypt_chunk_with_key(&inner, EncryptionSpec::salsa20(id, [1, 2, 3, 4]), &key, 0).unwrap();
        let chunk = ChunkData::from_compressed(CompressionMode::Encrypted, sealed, Some(6));
        let blob = BlteFile::multi_chunk(vec![chunk]).unwrap().build().unwrap();

        let error = Blte::new(&blob).unpack(&TactKeyStore::empty()).unwrap_err();
        assert_eq!(Blte::missing_key(&error), Some(id), "{error}");
        for name in ["0123456789ABCDEF", "0xefcdab8967452301"] {
            let keys = read_keys(&format!("# a comment\n{name} {}\n", "07".repeat(16)));
            assert_eq!(Blte::new(&blob).unpack(&keys).unwrap(), b"secret", "{name}");
        }
    }
}
