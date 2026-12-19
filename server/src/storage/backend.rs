use std::sync::Arc;

use crate::config::{Config, StorageKind};
use crate::storage::local::{LocalBlobStore, LocalPendingBlob, StoredBlob, TemporaryFile};
use crate::storage::s3::{S3BlobStore, S3PendingBlob};
use crate::storage::{BlobReader, ByteRange};

#[derive(Clone)]
pub enum Backend {
    Local(Arc<LocalBlobStore>),
    S3(Arc<S3BlobStore>),
}

pub enum PendingBackendBlob {
    Local(LocalPendingBlob),
    S3(S3PendingBlob),
}

impl PendingBackendBlob {
    pub async fn write(&mut self, chunk: &[u8]) -> anyhow::Result<()> {
        match self {
            Self::Local(pending) => pending.write(chunk).await,
            Self::S3(pending) => pending.write(chunk).await,
        }
    }
}

impl Backend {
    pub fn local(config: &Config) -> Self {
        Self::Local(Arc::new(LocalBlobStore::new(config.blobs_dir(), config.temp_dir())))
    }

    pub fn of_kind(config: &Config, kind: StorageKind) -> anyhow::Result<Self> {
        match kind {
            StorageKind::Local => Ok(Self::local(config)),
            StorageKind::S3 => Ok(Self::S3(Arc::new(S3BlobStore::new(&config.storage.s3)?))),
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            Self::Local(_) => "Local disk",
            Self::S3(_) => "S3 bucket",
        }
    }

    pub async fn begin_with_id(&self, blob_id: String) -> anyhow::Result<PendingBackendBlob> {
        match self {
            Self::Local(store) => Ok(PendingBackendBlob::Local(store.begin_with_id(blob_id).await?)),
            Self::S3(store) => Ok(PendingBackendBlob::S3(store.begin_with_id(blob_id).await?)),
        }
    }

    pub async fn commit(&self, pending: PendingBackendBlob) -> anyhow::Result<String> {
        match (self, pending) {
            (Self::Local(store), PendingBackendBlob::Local(pending)) => store.commit(pending).await,
            (Self::S3(store), PendingBackendBlob::S3(pending)) => store.commit(pending).await,
            _ => anyhow::bail!("upload was started on a different storage backend"),
        }
    }

    pub async fn abort(&self, pending: PendingBackendBlob) {
        match (self, pending) {
            (Self::Local(store), PendingBackendBlob::Local(pending)) => store.abort(pending).await,
            (Self::S3(store), PendingBackendBlob::S3(pending)) => store.abort(pending).await,
            _ => tracing::warn!("tried to abort an upload on a different storage backend"),
        }
    }

    pub async fn open(&self, blob_id: &str, range: Option<ByteRange>) -> anyhow::Result<BlobReader> {
        match self {
            Self::Local(store) => store.open(blob_id, range).await,
            Self::S3(store) => store.open(blob_id, range).await,
        }
    }

    pub async fn exists(&self, blob_id: &str) -> anyhow::Result<bool> {
        match self {
            Self::Local(store) => store.exists(blob_id).await,
            Self::S3(store) => store.exists(blob_id).await,
        }
    }

    pub async fn check_writable(&self) -> anyhow::Result<()> {
        match self {
            Self::Local(_) => Ok(()),
            Self::S3(store) => store.check_writable().await,
        }
    }

    pub async fn list_stored(&self) -> anyhow::Result<Vec<StoredBlob>> {
        match self {
            Self::Local(store) => store.list_stored().await,
            Self::S3(store) => store.list_stored().await,
        }
    }

    pub async fn list_temporary(&self) -> anyhow::Result<Vec<TemporaryFile>> {
        match self {
            Self::Local(store) => store.list_temporary().await,
            Self::S3(_) => Ok(Vec::new()),
        }
    }

    pub async fn delete(&self, blob_id: &str) -> anyhow::Result<()> {
        match self {
            Self::Local(store) => store.delete(blob_id).await,
            Self::S3(store) => store.delete(blob_id).await,
        }
    }
}
