use std::sync::Arc;

use anyhow::{Context, bail};
use axum::body::Bytes;
use futures_util::{StreamExt, TryStreamExt};
use object_store::aws::{AmazonS3, AmazonS3Builder};
use object_store::path::Path as ObjectPath;
use object_store::{GetOptions, GetRange, ObjectStore, PutPayload, WriteMultipart};
use tokio_util::io::StreamReader;

use crate::config::S3Config;
use crate::ids::is_valid_blob_id;
use crate::storage::local::StoredBlob;
use crate::storage::{BlobReader, ByteRange};

const MAX_PARTS_IN_FLIGHT: usize = 4;
const CHECK_OBJECT_NAME: &str = "zuludrive-write-check";
const CHECK_CONTENTS: &[u8] = b"zuludrive";

pub struct S3BlobStore {
    store: Arc<AmazonS3>,
    prefix: String,
}

pub struct S3PendingBlob {
    writer: WriteMultipart,
    blob_id: String,
}

impl S3PendingBlob {
    pub async fn write(&mut self, chunk: &[u8]) -> anyhow::Result<()> {
        self.writer
            .wait_for_capacity(MAX_PARTS_IN_FLIGHT)
            .await
            .context("failed to upload a part to S3")?;
        self.writer.write(chunk);
        Ok(())
    }
}

fn normalized_prefix(prefix: &str) -> String {
    let trimmed = prefix.trim_matches('/');
    if trimmed.is_empty() {
        String::new()
    } else {
        format!("{trimmed}/")
    }
}

impl S3BlobStore {
    pub fn new(config: &S3Config) -> anyhow::Result<Self> {
        if config.bucket.is_empty() {
            bail!("storage.s3.bucket must be set when storage.kind is s3");
        }
        let mut builder = AmazonS3Builder::new()
            .with_bucket_name(&config.bucket)
            .with_region(&config.region)
            .with_access_key_id(&config.access_key_id)
            .with_secret_access_key(&config.secret_access_key)
            .with_virtual_hosted_style_request(!config.path_style)
            .with_allow_http(config.allow_http);
        if let Some(endpoint) = &config.endpoint {
            builder = builder.with_endpoint(endpoint);
        }
        Ok(Self {
            store: Arc::new(builder.build().context("invalid S3 settings")?),
            prefix: normalized_prefix(&config.prefix),
        })
    }

    fn object_path(&self, blob_id: &str) -> anyhow::Result<ObjectPath> {
        if !is_valid_blob_id(blob_id) {
            bail!("invalid blob id: {blob_id}");
        }
        Ok(ObjectPath::from(format!(
            "{}blobs/{}/{}/{blob_id}",
            self.prefix,
            &blob_id[0..2],
            &blob_id[2..4]
        )))
    }

    pub async fn begin_with_id(&self, blob_id: String) -> anyhow::Result<S3PendingBlob> {
        let upload = self
            .store
            .put_multipart(&self.object_path(&blob_id)?)
            .await
            .context("failed to start an S3 upload")?;
        Ok(S3PendingBlob {
            writer: WriteMultipart::new(upload),
            blob_id,
        })
    }

    pub async fn commit(&self, pending: S3PendingBlob) -> anyhow::Result<String> {
        pending.writer.finish().await.context("failed to finish the S3 upload")?;
        Ok(pending.blob_id)
    }

    pub async fn abort(&self, pending: S3PendingBlob) {
        if let Err(error) = pending.writer.abort().await {
            tracing::warn!(%error, blob_id = %pending.blob_id, "failed to abort an S3 upload");
        }
    }

    pub async fn open(&self, blob_id: &str, range: Option<ByteRange>) -> anyhow::Result<BlobReader> {
        let options = GetOptions {
            range: range.map(|range| GetRange::Bounded(range.start..range.end_inclusive + 1)),
            ..GetOptions::default()
        };
        let result = self
            .store
            .get_opts(&self.object_path(blob_id)?, options)
            .await
            .with_context(|| format!("failed to open blob {blob_id}"))?;
        let stream = result.into_stream().map_err(std::io::Error::other);
        Ok(Box::pin(StreamReader::new(stream)))
    }

    pub async fn delete(&self, blob_id: &str) -> anyhow::Result<()> {
        match self.store.delete(&self.object_path(blob_id)?).await {
            Ok(()) | Err(object_store::Error::NotFound { .. }) => Ok(()),
            Err(error) => Err(error).context("failed to delete an S3 object"),
        }
    }

    pub async fn exists(&self, blob_id: &str) -> anyhow::Result<bool> {
        match self.store.head(&self.object_path(blob_id)?).await {
            Ok(_) => Ok(true),
            Err(object_store::Error::NotFound { .. }) => Ok(false),
            Err(error) => Err(error).context("failed to check an S3 object"),
        }
    }

    pub async fn list_stored(&self) -> anyhow::Result<Vec<StoredBlob>> {
        let prefix = ObjectPath::from(format!("{}blobs", self.prefix));
        let mut listing = self.store.list(Some(&prefix));
        let mut stored = Vec::new();
        while let Some(object) = listing.next().await {
            let object = object.context("failed to list S3 objects")?;
            let Some(name) = object.location.filename() else {
                continue;
            };
            if is_valid_blob_id(name) {
                stored.push(StoredBlob {
                    blob_id: name.to_string(),
                    size_bytes: object.size as u64,
                    modified_at: object.last_modified.timestamp(),
                });
            }
        }
        Ok(stored)
    }

    pub async fn check_writable(&self) -> anyhow::Result<()> {
        let path = ObjectPath::from(format!("{}{CHECK_OBJECT_NAME}", self.prefix));
        self.store
            .put(&path, PutPayload::from(Bytes::from_static(CHECK_CONTENTS)))
            .await
            .context("cannot write to the S3 bucket")?;
        let read_back = self
            .store
            .get(&path)
            .await
            .context("cannot read from the S3 bucket")?
            .bytes()
            .await?;
        if read_back.as_ref() != CHECK_CONTENTS {
            bail!("the S3 bucket returned different data than was written");
        }
        self.store.delete(&path).await.context("cannot delete from the S3 bucket")?;
        Ok(())
    }
}
