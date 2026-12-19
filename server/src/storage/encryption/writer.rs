use crate::storage::encryption::format::{BlobHeader, CHUNK_BYTES, ChunkCipher};
use crate::storage::encryption::keys::{MasterKey, random_data_key};

pub struct ChunkEncryptor {
    cipher: ChunkCipher,
    buffer: Vec<u8>,
    next_index: u64,
}

impl ChunkEncryptor {
    pub fn start(master_key: &MasterKey, blob_id: &str) -> anyhow::Result<(Self, Vec<u8>)> {
        let data_key = random_data_key();
        let context = BlobHeader::key_context(master_key.id(), blob_id);
        let header = BlobHeader {
            key_id: *master_key.id(),
            wrapped_key: master_key.wrap(&data_key, &context)?,
        };
        let encryptor = Self {
            cipher: ChunkCipher::new(&data_key),
            buffer: Vec::with_capacity(CHUNK_BYTES),
            next_index: 0,
        };
        Ok((encryptor, header.to_bytes()))
    }

    pub fn push(&mut self, mut data: &[u8]) -> anyhow::Result<Vec<u8>> {
        let mut sealed = Vec::new();
        while !data.is_empty() {
            let room = CHUNK_BYTES - self.buffer.len();
            let (taken, rest) = data.split_at(room.min(data.len()));
            self.buffer.extend_from_slice(taken);
            data = rest;
            if self.buffer.len() == CHUNK_BYTES {
                sealed.extend(self.cipher.seal(self.next_index, false, &self.buffer)?);
                self.next_index += 1;
                self.buffer.clear();
            }
        }
        Ok(sealed)
    }

    pub fn finish(self) -> anyhow::Result<Vec<u8>> {
        self.cipher.seal(self.next_index, true, &self.buffer)
    }
}
