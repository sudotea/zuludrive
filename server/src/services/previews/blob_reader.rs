use std::io::{self, Read, Seek, SeekFrom};

use tokio::io::AsyncReadExt;
use tokio::runtime::Handle;

use crate::storage::{BlobStore, ByteRange};

const CHUNK_BYTES: u64 = 256 * 1024;

pub struct RangedBlobReader {
    blob_store: BlobStore,
    blob_id: String,
    length: u64,
    position: u64,
    buffer: Vec<u8>,
    buffer_start: u64,
    runtime: Handle,
}

impl RangedBlobReader {
    pub fn new(blob_store: BlobStore, blob_id: String, length: u64, runtime: Handle) -> Self {
        Self {
            blob_store,
            blob_id,
            length,
            position: 0,
            buffer: Vec::new(),
            buffer_start: 0,
            runtime,
        }
    }

    fn buffered(&self) -> Option<&[u8]> {
        let buffer_end = self.buffer_start + self.buffer.len() as u64;
        (self.position >= self.buffer_start && self.position < buffer_end)
            .then(|| &self.buffer[(self.position - self.buffer_start) as usize..])
    }

    fn fill(&mut self) -> io::Result<()> {
        let range = ByteRange {
            start: self.position,
            end_inclusive: (self.position + CHUNK_BYTES).min(self.length) - 1,
        };
        let blob_store = self.blob_store.clone();
        let blob_id = self.blob_id.clone();
        let chunk = self.runtime.block_on(async move {
            let mut reader = blob_store.open(&blob_id, Some(range)).await.map_err(io::Error::other)?;
            let mut chunk = Vec::new();
            reader.read_to_end(&mut chunk).await?;
            Ok::<_, io::Error>(chunk)
        })?;
        if chunk.is_empty() {
            return Err(io::Error::new(io::ErrorKind::UnexpectedEof, "the stored file ended early"));
        }
        self.buffer = chunk;
        self.buffer_start = self.position;
        Ok(())
    }
}

impl Read for RangedBlobReader {
    fn read(&mut self, output: &mut [u8]) -> io::Result<usize> {
        if output.is_empty() || self.position >= self.length {
            return Ok(0);
        }
        if self.buffered().is_none() {
            self.fill()?;
        }
        let available = self.buffered().unwrap_or_default();
        let count = available.len().min(output.len());
        output[..count].copy_from_slice(&available[..count]);
        self.position += count as u64;
        Ok(count)
    }
}

impl Seek for RangedBlobReader {
    fn seek(&mut self, target: SeekFrom) -> io::Result<u64> {
        let new_position = match target {
            SeekFrom::Start(offset) => Some(offset),
            SeekFrom::End(offset) => self.length.checked_add_signed(offset),
            SeekFrom::Current(offset) => self.position.checked_add_signed(offset),
        }
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "seek before the start of the file"))?;
        self.position = new_position;
        Ok(new_position)
    }
}
