use std::io::{Error, ErrorKind};

use axum::body::Bytes;
use futures_util::stream;
use tokio::io::{AsyncRead, AsyncReadExt};
use tokio_util::io::StreamReader;

use crate::storage::BlobReader;
use crate::storage::encryption::format::{ChunkCipher, ChunkPosition, SEALED_CHUNK_BYTES, TAG_BYTES};

struct DecryptState {
    source: BlobReader,
    cipher: ChunkCipher,
    index: u64,
    skip: usize,
    remaining: Option<u64>,
    is_finished: bool,
}

pub async fn read_up_to<R: AsyncRead + Unpin + ?Sized>(reader: &mut R, buffer: &mut [u8]) -> std::io::Result<usize> {
    let mut filled = 0;
    while filled < buffer.len() {
        let read = reader.read(&mut buffer[filled..]).await?;
        if read == 0 {
            break;
        }
        filled += read;
    }
    Ok(filled)
}

async fn next_piece(mut state: DecryptState) -> std::io::Result<Option<(Bytes, DecryptState)>> {
    if state.is_finished || state.remaining == Some(0) {
        return Ok(None);
    }

    let mut sealed = vec![0u8; SEALED_CHUNK_BYTES];
    let filled = read_up_to(&mut state.source, &mut sealed).await?;
    if filled < TAG_BYTES {
        return Err(Error::new(ErrorKind::UnexpectedEof, "the stored file ends too early"));
    }
    let is_last = filled < SEALED_CHUNK_BYTES;
    let mut plain = state.cipher.open(state.index, is_last, &sealed[..filled])?;
    state.index += 1;
    state.is_finished = is_last;

    let skipped = std::mem::take(&mut state.skip).min(plain.len());
    plain.drain(..skipped);
    if let Some(remaining) = state.remaining.as_mut() {
        let kept = (*remaining).min(plain.len() as u64);
        plain.truncate(kept as usize);
        *remaining -= kept;
    }
    Ok(Some((Bytes::from(plain), state)))
}

pub fn decrypting_reader(source: BlobReader, cipher: ChunkCipher, position: ChunkPosition) -> BlobReader {
    let state = DecryptState {
        source,
        cipher,
        index: position.first_chunk,
        skip: position.skip,
        remaining: position.length,
        is_finished: false,
    };
    Box::pin(StreamReader::new(stream::try_unfold(state, next_piece)))
}
