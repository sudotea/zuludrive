use std::io::Cursor;
use std::sync::Arc;

use anyhow::anyhow;
use tokio::io::AsyncReadExt;

use crate::hex::to_hex;
use crate::storage::backend::{Backend, PendingBackendBlob};
use crate::storage::encryption::format::{BlobHeader, ChunkCipher, ChunkPosition, ChunkSpan, HEADER_BYTES};
use crate::storage::encryption::keys::{KeyId, KeyRing};
use crate::storage::encryption::reader::{decrypting_reader, read_up_to};
use crate::storage::encryption::writer::ChunkEncryptor;
use crate::storage::local::{StoredBlob, TemporaryFile};
use crate::storage::{BlobReader, ByteRange};

#[derive(Clone)]
pub struct BlobStore {
    backend: Backend,
    keys: Arc<KeyRing>,
}

pub struct PendingBlob {
    inner: PendingBackendBlob,
    encryptor: Option<ChunkEncryptor>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlobProtection {
    Plain,
    Encrypted { key_id: KeyId },
}

impl PendingBlob {
    pub async fn write(&mut self, chunk: &[u8]) -> anyhow::Result<()> {
        match &mut self.encryptor {
            Some(encryptor) => {
                let sealed = encryptor.push(chunk)?;
                if sealed.is_empty() {
                    return Ok(());
                }
                self.inner.write(&sealed).await
            }
            None => self.inner.write(chunk).await,
        }
    }
}

impl BlobStore {
    pub fn new(backend: Backend, keys: KeyRing) -> Self {
        Self {
            backend,
            keys: Arc::new(keys),
        }
    }

    pub fn label(&self) -> &'static str {
        self.backend.label()
    }

    pub fn keys(&self) -> &KeyRing {
        &self.keys
    }

    pub async fn begin(&self) -> anyhow::Result<PendingBlob> {
        self.begin_with_id(crate::ids::new_blob_id()).await
    }

    pub async fn begin_with_id(&self, blob_id: String) -> anyhow::Result<PendingBlob> {
        let Some(master_key) = self.keys.current() else {
            let inner = self.backend.begin_with_id(blob_id).await?;
            return Ok(PendingBlob { inner, encryptor: None });
        };
        let (encryptor, header) = ChunkEncryptor::start(master_key, &blob_id)?;
        let mut inner = self.backend.begin_with_id(blob_id).await?;
        if let Err(error) = inner.write(&header).await {
            self.backend.abort(inner).await;
            return Err(error);
        }
        Ok(PendingBlob {
            inner,
            encryptor: Some(encryptor),
        })
    }

    pub async fn commit(&self, pending: PendingBlob) -> anyhow::Result<String> {
        let PendingBlob { mut inner, encryptor } = pending;
        if let Some(encryptor) = encryptor {
            let written = match encryptor.finish() {
                Ok(last_chunk) => inner.write(&last_chunk).await,
                Err(error) => Err(error),
            };
            if let Err(error) = written {
                self.backend.abort(inner).await;
                return Err(error);
            }
        }
        self.backend.commit(inner).await
    }

    pub async fn abort(&self, pending: PendingBlob) {
        self.backend.abort(pending.inner).await;
    }

    pub async fn open(&self, blob_id: &str, range: Option<ByteRange>) -> anyhow::Result<BlobReader> {
        match range {
            None => self.open_whole(blob_id).await,
            Some(range) => self.open_range(blob_id, range).await,
        }
    }

    async fn open_whole(&self, blob_id: &str) -> anyhow::Result<BlobReader> {
        let mut source = self.backend.open(blob_id, None).await?;
        let mut prefix = vec![0u8; HEADER_BYTES];
        let filled = read_up_to(&mut source, &mut prefix).await?;
        prefix.truncate(filled);
        match BlobHeader::parse(&prefix) {
            None => Ok(Box::pin(Cursor::new(prefix).chain(source))),
            Some(header) => {
                let cipher = self.chunk_cipher(blob_id, &header)?;
                Ok(decrypting_reader(source, cipher, ChunkPosition::whole()))
            }
        }
    }

    async fn open_range(&self, blob_id: &str, range: ByteRange) -> anyhow::Result<BlobReader> {
        let prefix = self.read_prefix(blob_id).await?;
        let Some(header) = BlobHeader::parse(&prefix) else {
            return self.backend.open(blob_id, Some(range)).await;
        };
        let cipher = self.chunk_cipher(blob_id, &header)?;
        let span = ChunkSpan::covering(range);
        let source = self.backend.open(blob_id, Some(span.sealed)).await?;
        Ok(decrypting_reader(source, cipher, span.position))
    }

    async fn read_prefix(&self, blob_id: &str) -> anyhow::Result<Vec<u8>> {
        let header_range = ByteRange {
            start: 0,
            end_inclusive: HEADER_BYTES as u64 - 1,
        };
        let mut source = match self.backend.open(blob_id, Some(header_range)).await {
            Ok(source) => source,
            Err(_) => self.backend.open(blob_id, None).await?,
        };
        let mut prefix = vec![0u8; HEADER_BYTES];
        let filled = read_up_to(&mut source, &mut prefix).await?;
        prefix.truncate(filled);
        Ok(prefix)
    }

    fn chunk_cipher(&self, blob_id: &str, header: &BlobHeader) -> anyhow::Result<ChunkCipher> {
        let master_key = self.keys.find(&header.key_id).ok_or_else(|| {
            anyhow!(
                "blob {blob_id} is encrypted with key {}, which is not in the encryption settings",
                to_hex(&header.key_id)
            )
        })?;
        let context = BlobHeader::key_context(&header.key_id, blob_id);
        let data_key = master_key.unwrap(&header.wrapped_key, &context)?;
        Ok(ChunkCipher::new(&data_key))
    }

    pub async fn protection(&self, blob_id: &str) -> anyhow::Result<BlobProtection> {
        let prefix = self.read_prefix(blob_id).await?;
        Ok(match BlobHeader::parse(&prefix) {
            Some(header) => BlobProtection::Encrypted { key_id: header.key_id },
            None => BlobProtection::Plain,
        })
    }

    pub fn is_up_to_date(&self, protection: BlobProtection) -> bool {
        match (self.keys.current(), protection) {
            (None, BlobProtection::Plain) => true,
            (Some(master_key), BlobProtection::Encrypted { key_id }) => *master_key.id() == key_id,
            _ => false,
        }
    }

    pub async fn exists(&self, blob_id: &str) -> anyhow::Result<bool> {
        self.backend.exists(blob_id).await
    }

    pub async fn check_writable(&self) -> anyhow::Result<()> {
        self.backend.check_writable().await
    }

    pub async fn list_stored(&self) -> anyhow::Result<Vec<StoredBlob>> {
        self.backend.list_stored().await
    }

    pub async fn list_temporary(&self) -> anyhow::Result<Vec<TemporaryFile>> {
        self.backend.list_temporary().await
    }

    pub async fn delete(&self, blob_id: &str) -> anyhow::Result<()> {
        self.backend.delete(blob_id).await
    }
}
