pub mod backend;
pub mod copy;
pub mod encryption;
pub mod local;
pub mod s3;
pub mod store;

use std::pin::Pin;

use tokio::io::AsyncRead;

use crate::config::{Config, StorageKind};
use crate::storage::backend::Backend;
use crate::storage::encryption::keys::KeyRing;

pub use crate::storage::store::{BlobStore, PendingBlob};

pub type BlobReader = Pin<Box<dyn AsyncRead + Send>>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ByteRange {
    pub start: u64,
    pub end_inclusive: u64,
}

impl ByteRange {
    pub fn length(&self) -> u64 {
        self.end_inclusive - self.start + 1
    }
}

#[cfg(test)]
pub fn local_store(config: &Config) -> BlobStore {
    BlobStore::new(Backend::local(config), KeyRing::default())
}

pub fn store_of_kind(config: &Config, kind: StorageKind) -> anyhow::Result<BlobStore> {
    let keys = KeyRing::load(&config.encryption)?;
    Ok(BlobStore::new(Backend::of_kind(config, kind)?, keys))
}

pub fn configured_store(config: &Config) -> anyhow::Result<BlobStore> {
    store_of_kind(config, config.storage.kind)
}
