use std::io::{ErrorKind, SeekFrom};
use std::path::{Path, PathBuf};

use anyhow::{Context, bail};
use tokio::fs::{self, File};
use tokio::io::{AsyncReadExt, AsyncSeekExt, AsyncWriteExt};

use crate::ids::is_valid_blob_id;
#[cfg(test)]
use crate::ids::new_blob_id;
use crate::storage::{BlobReader, ByteRange};

const TEMP_FILE_EXTENSION: &str = "part";

pub struct StoredBlob {
    pub blob_id: String,
    pub size_bytes: u64,
    pub modified_at: i64,
}

pub struct TemporaryFile {
    pub path: PathBuf,
    pub modified_at: i64,
}

fn modified_unix(metadata: &std::fs::Metadata) -> i64 {
    metadata
        .modified()
        .ok()
        .and_then(|modified| modified.duration_since(std::time::UNIX_EPOCH).ok())
        .map_or(0, |elapsed| elapsed.as_secs() as i64)
}

pub struct LocalBlobStore {
    blobs_dir: PathBuf,
    temp_dir: PathBuf,
}

pub struct LocalPendingBlob {
    file: File,
    temp_path: PathBuf,
    blob_id: String,
}

impl LocalPendingBlob {
    pub async fn write(&mut self, chunk: &[u8]) -> anyhow::Result<()> {
        self.file
            .write_all(chunk)
            .await
            .context("failed to write upload chunk")
    }
}

impl LocalBlobStore {
    pub fn new(blobs_dir: PathBuf, temp_dir: PathBuf) -> Self {
        Self { blobs_dir, temp_dir }
    }

    fn blob_path(&self, blob_id: &str) -> anyhow::Result<PathBuf> {
        if !is_valid_blob_id(blob_id) {
            bail!("invalid blob id: {blob_id}");
        }

        Ok(self
            .blobs_dir
            .join(&blob_id[0..2])
            .join(&blob_id[2..4])
            .join(blob_id))
    }

    #[cfg(test)]
    pub async fn begin(&self) -> anyhow::Result<LocalPendingBlob> {
        self.begin_with_id(new_blob_id()).await
    }

    pub async fn begin_with_id(&self, blob_id: String) -> anyhow::Result<LocalPendingBlob> {
        self.blob_path(&blob_id)?;
        let temp_path = self.temp_dir.join(format!("{blob_id}.{TEMP_FILE_EXTENSION}"));
        let file = File::create(&temp_path)
            .await
            .with_context(|| format!("failed to create temp file {}", temp_path.display()))?;

        Ok(LocalPendingBlob {
            file,
            temp_path,
            blob_id,
        })
    }

    pub async fn commit(&self, mut pending: LocalPendingBlob) -> anyhow::Result<String> {
        pending.file.flush().await?;
        pending.file.sync_all().await.context("failed to sync upload")?;
        drop(pending.file);

        let final_path = self.blob_path(&pending.blob_id)?;
        let parent_dir = final_path
            .parent()
            .context("blob path has no parent directory")?;
        fs::create_dir_all(parent_dir).await?;
        fs::rename(&pending.temp_path, &final_path)
            .await
            .context("failed to move upload into blob storage")?;
        sync_directory(parent_dir).await;

        Ok(pending.blob_id)
    }

    pub async fn abort(&self, pending: LocalPendingBlob) {
        drop(pending.file);
        if let Err(error) = fs::remove_file(&pending.temp_path).await {
            tracing::warn!(%error, path = %pending.temp_path.display(), "failed to remove temp upload");
        }
    }

    pub async fn open(&self, blob_id: &str, range: Option<ByteRange>) -> anyhow::Result<BlobReader> {
        let path = self.blob_path(blob_id)?;
        let mut file = File::open(&path)
            .await
            .with_context(|| format!("failed to open blob {blob_id}"))?;

        match range {
            Some(range) => {
                file.seek(SeekFrom::Start(range.start)).await?;
                Ok(Box::pin(file.take(range.length())))
            }
            None => Ok(Box::pin(file)),
        }
    }

    pub async fn list_stored(&self) -> anyhow::Result<Vec<StoredBlob>> {
        let mut stored = Vec::new();
        let mut pending_directories = vec![self.blobs_dir.clone()];
        while let Some(directory) = pending_directories.pop() {
            let mut entries = match fs::read_dir(&directory).await {
                Ok(entries) => entries,
                Err(error) if error.kind() == ErrorKind::NotFound => continue,
                Err(error) => return Err(error).with_context(|| format!("failed to read {}", directory.display())),
            };
            while let Some(entry) = entries.next_entry().await? {
                let metadata = entry.metadata().await?;
                if metadata.is_dir() {
                    pending_directories.push(entry.path());
                    continue;
                }
                let name = entry.file_name().to_string_lossy().into_owned();
                if is_valid_blob_id(&name) {
                    stored.push(StoredBlob {
                        modified_at: modified_unix(&metadata),
                        size_bytes: metadata.len(),
                        blob_id: name,
                    });
                }
            }
        }
        Ok(stored)
    }

    pub async fn list_temporary(&self) -> anyhow::Result<Vec<TemporaryFile>> {
        let mut temporary = Vec::new();
        let mut entries = match fs::read_dir(&self.temp_dir).await {
            Ok(entries) => entries,
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(temporary),
            Err(error) => return Err(error.into()),
        };
        while let Some(entry) = entries.next_entry().await? {
            let metadata = entry.metadata().await?;
            if metadata.is_file() {
                temporary.push(TemporaryFile {
                    path: entry.path(),
                    modified_at: modified_unix(&metadata),
                });
            }
        }
        Ok(temporary)
    }

    pub async fn exists(&self, blob_id: &str) -> anyhow::Result<bool> {
        Ok(fs::try_exists(self.blob_path(blob_id)?).await?)
    }

    pub async fn delete(&self, blob_id: &str) -> anyhow::Result<()> {
        let path = self.blob_path(blob_id)?;
        match fs::remove_file(&path).await {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
            Err(error) => Err(error).with_context(|| format!("failed to delete blob {blob_id}")),
        }
    }
}

#[cfg(unix)]
async fn sync_directory(directory: &Path) {
    if let Ok(directory_handle) = File::open(directory).await {
        let _ = directory_handle.sync_all().await;
    }
}

#[cfg(not(unix))]
async fn sync_directory(_directory: &Path) {}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_store() -> (LocalBlobStore, PathBuf) {
        let root = std::env::temp_dir().join(format!("zuludrive-test-{}", new_blob_id()));
        let blobs_dir = root.join("blobs");
        let temp_dir = root.join("tmp");
        std::fs::create_dir_all(&blobs_dir).unwrap();
        std::fs::create_dir_all(&temp_dir).unwrap();
        (LocalBlobStore::new(blobs_dir, temp_dir), root)
    }

    async fn read_all(mut reader: BlobReader) -> Vec<u8> {
        let mut contents = Vec::new();
        reader.read_to_end(&mut contents).await.unwrap();
        contents
    }

    #[tokio::test]
    async fn write_commit_read_and_delete() {
        let (store, root) = temp_store();

        let mut pending = store.begin().await.unwrap();
        pending.write(b"hello ").await.unwrap();
        pending.write(b"world").await.unwrap();
        let blob_id = store.commit(pending).await.unwrap();

        let full = read_all(store.open(&blob_id, None).await.unwrap()).await;
        assert_eq!(full, b"hello world");

        let range = ByteRange { start: 6, end_inclusive: 10 };
        let partial = read_all(store.open(&blob_id, Some(range)).await.unwrap()).await;
        assert_eq!(partial, b"world");

        store.delete(&blob_id).await.unwrap();
        assert!(store.open(&blob_id, None).await.is_err());
        store.delete(&blob_id).await.unwrap();

        std::fs::remove_dir_all(root).unwrap();
    }

    #[tokio::test]
    async fn abort_removes_temp_file() {
        let (store, root) = temp_store();

        let mut pending = store.begin().await.unwrap();
        pending.write(b"partial").await.unwrap();
        let temp_path = pending.temp_path.clone();
        store.abort(pending).await;

        assert!(!temp_path.exists());
        std::fs::remove_dir_all(root).unwrap();
    }
}
