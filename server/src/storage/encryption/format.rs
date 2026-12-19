use std::io::{Error, ErrorKind};

use anyhow::anyhow;
use chacha20poly1305::aead::Aead;
use chacha20poly1305::{ChaCha20Poly1305, Key, KeyInit, Nonce};

use crate::storage::ByteRange;
use crate::storage::encryption::keys::{DataKey, KEY_ID_BYTES, KeyId, WRAP_NONCE_BYTES, WRAPPED_KEY_BYTES, WrappedKey};

pub const MAGIC: &[u8; 8] = b"ZDCRYPT1";
pub const HEADER_BYTES: usize = MAGIC.len() + KEY_ID_BYTES + WRAP_NONCE_BYTES + WRAPPED_KEY_BYTES;
pub const CHUNK_BYTES: usize = 64 * 1024;
pub const TAG_BYTES: usize = 16;
pub const SEALED_CHUNK_BYTES: usize = CHUNK_BYTES + TAG_BYTES;

const CHUNK_NONCE_BYTES: usize = 12;

pub struct BlobHeader {
    pub key_id: KeyId,
    pub wrapped_key: WrappedKey,
}

impl BlobHeader {
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(HEADER_BYTES);
        bytes.extend_from_slice(MAGIC);
        bytes.extend_from_slice(&self.key_id);
        bytes.extend_from_slice(&self.wrapped_key.nonce);
        bytes.extend_from_slice(&self.wrapped_key.sealed);
        bytes
    }

    pub fn parse(bytes: &[u8]) -> Option<Self> {
        if bytes.len() < HEADER_BYTES || !bytes.starts_with(MAGIC) {
            return None;
        }
        let rest = &bytes[MAGIC.len()..HEADER_BYTES];
        let (key_id, rest) = rest.split_at(KEY_ID_BYTES);
        let (nonce, sealed) = rest.split_at(WRAP_NONCE_BYTES);
        Some(Self {
            key_id: key_id.try_into().ok()?,
            wrapped_key: WrappedKey {
                nonce: nonce.try_into().ok()?,
                sealed: sealed.try_into().ok()?,
            },
        })
    }

    pub fn key_context(key_id: &KeyId, blob_id: &str) -> Vec<u8> {
        let mut context = Vec::with_capacity(MAGIC.len() + KEY_ID_BYTES + blob_id.len());
        context.extend_from_slice(MAGIC);
        context.extend_from_slice(key_id);
        context.extend_from_slice(blob_id.as_bytes());
        context
    }
}

pub struct ChunkCipher {
    cipher: ChaCha20Poly1305,
}

fn chunk_nonce(index: u64, is_last: bool) -> [u8; CHUNK_NONCE_BYTES] {
    let mut nonce = [0u8; CHUNK_NONCE_BYTES];
    nonce[..8].copy_from_slice(&index.to_be_bytes());
    nonce[CHUNK_NONCE_BYTES - 1] = u8::from(is_last);
    nonce
}

impl ChunkCipher {
    pub fn new(data_key: &DataKey) -> Self {
        Self {
            cipher: ChaCha20Poly1305::new(Key::from_slice(data_key)),
        }
    }

    pub fn seal(&self, index: u64, is_last: bool, plain: &[u8]) -> anyhow::Result<Vec<u8>> {
        self.cipher
            .encrypt(Nonce::from_slice(&chunk_nonce(index, is_last)), plain)
            .map_err(|_| anyhow!("failed to encrypt a part of the file"))
    }

    pub fn open(&self, index: u64, is_last: bool, sealed: &[u8]) -> std::io::Result<Vec<u8>> {
        self.cipher
            .decrypt(Nonce::from_slice(&chunk_nonce(index, is_last)), sealed)
            .map_err(|_| Error::new(ErrorKind::InvalidData, "a part of the stored file failed its integrity check"))
    }
}

pub struct ChunkPosition {
    pub first_chunk: u64,
    pub skip: usize,
    pub length: Option<u64>,
}

impl ChunkPosition {
    pub fn whole() -> Self {
        Self {
            first_chunk: 0,
            skip: 0,
            length: None,
        }
    }
}

pub struct ChunkSpan {
    pub sealed: ByteRange,
    pub position: ChunkPosition,
}

impl ChunkSpan {
    pub fn covering(range: ByteRange) -> Self {
        let chunk_bytes = CHUNK_BYTES as u64;
        let sealed_chunk_bytes = SEALED_CHUNK_BYTES as u64;
        let header_bytes = HEADER_BYTES as u64;
        let first_chunk = range.start / chunk_bytes;
        let last_chunk = range.end_inclusive / chunk_bytes;
        Self {
            sealed: ByteRange {
                start: header_bytes + first_chunk * sealed_chunk_bytes,
                end_inclusive: header_bytes + (last_chunk + 1) * sealed_chunk_bytes - 1,
            },
            position: ChunkPosition {
                first_chunk,
                skip: (range.start % chunk_bytes) as usize,
                length: Some(range.length()),
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage::encryption::keys::random_data_key;

    #[test]
    fn header_round_trips() {
        let header = BlobHeader {
            key_id: [7u8; KEY_ID_BYTES],
            wrapped_key: WrappedKey {
                nonce: [1u8; WRAP_NONCE_BYTES],
                sealed: [2u8; WRAPPED_KEY_BYTES],
            },
        };
        let bytes = header.to_bytes();
        assert_eq!(bytes.len(), HEADER_BYTES);
        let parsed = BlobHeader::parse(&bytes).unwrap();
        assert_eq!(parsed.key_id, header.key_id);
        assert_eq!(parsed.wrapped_key.sealed, header.wrapped_key.sealed);
        assert!(BlobHeader::parse(b"plain text file").is_none());
    }

    #[test]
    fn chunks_open_only_at_their_own_position() {
        let cipher = ChunkCipher::new(&random_data_key());
        let sealed = cipher.seal(3, false, b"hello").unwrap();
        assert_eq!(cipher.open(3, false, &sealed).unwrap(), b"hello");
        assert!(cipher.open(4, false, &sealed).is_err());
        assert!(cipher.open(3, true, &sealed).is_err());
    }

    #[test]
    fn spans_cover_whole_chunks() {
        let chunk = CHUNK_BYTES as u64;
        let span = ChunkSpan::covering(ByteRange {
            start: chunk + 10,
            end_inclusive: 2 * chunk + 5,
        });
        assert_eq!(span.position.first_chunk, 1);
        assert_eq!(span.position.skip, 10);
        assert_eq!(span.position.length, Some(chunk - 4));
        assert_eq!(span.sealed.start, (HEADER_BYTES + SEALED_CHUNK_BYTES) as u64);
        assert_eq!(span.sealed.end_inclusive, (HEADER_BYTES + 3 * SEALED_CHUNK_BYTES) as u64 - 1);
    }
}
