use std::path::PathBuf;

use tokio::io::AsyncReadExt;

use crate::config::EncryptionConfig;
use crate::ids::new_blob_id;
use crate::storage::backend::Backend;
use crate::storage::copy::copy_blob;
use crate::storage::encryption::format::{CHUNK_BYTES, HEADER_BYTES, MAGIC};
use crate::storage::encryption::keys::{KeyRing, generate_key_text};
use crate::storage::local::LocalBlobStore;
use crate::storage::store::BlobProtection;
use crate::storage::{BlobStore, ByteRange};

struct TestStorage {
    root: PathBuf,
}

impl TestStorage {
    fn new() -> Self {
        let root = std::env::temp_dir().join(format!("zuludrive-encryption-test-{}", new_blob_id()));
        std::fs::create_dir_all(root.join("blobs")).unwrap();
        std::fs::create_dir_all(root.join("tmp")).unwrap();
        Self { root }
    }

    fn store(&self, config: EncryptionConfig) -> BlobStore {
        let backend = Backend::Local(std::sync::Arc::new(LocalBlobStore::new(
            self.root.join("blobs"),
            self.root.join("tmp"),
        )));
        BlobStore::new(backend, KeyRing::load(&config).unwrap())
    }

    fn raw_bytes(&self, blob_id: &str) -> Vec<u8> {
        std::fs::read(self.root.join("blobs").join(&blob_id[0..2]).join(&blob_id[2..4]).join(blob_id)).unwrap()
    }
}

impl Drop for TestStorage {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

fn with_key(key: &str) -> EncryptionConfig {
    EncryptionConfig {
        key: Some(key.to_string()),
        ..EncryptionConfig::default()
    }
}

fn sample(length: usize) -> Vec<u8> {
    (0..length).map(|index| (index * 31 % 251) as u8).collect()
}

async fn store_bytes(store: &BlobStore, contents: &[u8]) -> String {
    let mut pending = store.begin().await.unwrap();
    for piece in contents.chunks(10_000) {
        pending.write(piece).await.unwrap();
    }
    store.commit(pending).await.unwrap()
}

async fn read_bytes(store: &BlobStore, blob_id: &str, range: Option<ByteRange>) -> anyhow::Result<Vec<u8>> {
    let mut reader = store.open(blob_id, range).await?;
    let mut contents = Vec::new();
    reader.read_to_end(&mut contents).await?;
    Ok(contents)
}

#[tokio::test]
async fn encrypted_files_read_back_whole_and_in_ranges() {
    let storage = TestStorage::new();
    let store = storage.store(with_key(&generate_key_text()));
    let lengths = [0, 1, CHUNK_BYTES - 1, CHUNK_BYTES, CHUNK_BYTES + 1, 3 * CHUNK_BYTES + 77];

    for length in lengths {
        let contents = sample(length);
        let blob_id = store_bytes(&store, &contents).await;
        assert_eq!(read_bytes(&store, &blob_id, None).await.unwrap(), contents);
        assert!(storage.raw_bytes(&blob_id).starts_with(MAGIC));

        if length == 0 {
            continue;
        }
        let last = length as u64 - 1;
        let ranges = [
            (0, last),
            (0, 0),
            (last, last),
            (last / 2, last),
            (last / 3, (last / 3 + CHUNK_BYTES as u64).min(last)),
        ];
        for (start, end_inclusive) in ranges {
            let range = ByteRange { start, end_inclusive };
            let expected = &contents[start as usize..=end_inclusive as usize];
            assert_eq!(read_bytes(&store, &blob_id, Some(range)).await.unwrap(), expected);
        }
    }
}

#[tokio::test]
async fn plain_files_stay_readable_after_turning_encryption_on() {
    let storage = TestStorage::new();
    let plain_store = storage.store(EncryptionConfig::default());
    let contents = sample(CHUNK_BYTES + 500);
    let blob_id = store_bytes(&plain_store, &contents).await;

    let encrypted_store = storage.store(with_key(&generate_key_text()));
    assert_eq!(encrypted_store.protection(&blob_id).await.unwrap(), BlobProtection::Plain);
    assert_eq!(read_bytes(&encrypted_store, &blob_id, None).await.unwrap(), contents);
    let range = ByteRange { start: 10, end_inclusive: 20 };
    assert_eq!(read_bytes(&encrypted_store, &blob_id, Some(range)).await.unwrap(), &contents[10..=20]);
}

#[tokio::test]
async fn rewriting_moves_files_to_the_current_key() {
    let storage = TestStorage::new();
    let old_key = generate_key_text();
    let old_store = storage.store(with_key(&old_key));
    let contents = sample(2 * CHUNK_BYTES + 3);
    let blob_id = store_bytes(&old_store, &contents).await;

    let rotated = storage.store(EncryptionConfig {
        key: Some(generate_key_text()),
        previous_keys: vec![old_key],
        ..EncryptionConfig::default()
    });
    let before = rotated.protection(&blob_id).await.unwrap();
    assert!(!rotated.is_up_to_date(before));

    copy_blob(&rotated, &rotated, &blob_id).await.unwrap();
    let after = rotated.protection(&blob_id).await.unwrap();
    assert!(rotated.is_up_to_date(after));
    assert_eq!(read_bytes(&rotated, &blob_id, None).await.unwrap(), contents);
}

#[tokio::test]
async fn wrong_keys_and_damaged_files_fail() {
    let storage = TestStorage::new();
    let store = storage.store(with_key(&generate_key_text()));
    let contents = sample(CHUNK_BYTES + 10);
    let blob_id = store_bytes(&store, &contents).await;

    let other_store = storage.store(with_key(&generate_key_text()));
    assert!(read_bytes(&other_store, &blob_id, None).await.is_err());
    let keyless_store = storage.store(EncryptionConfig::default());
    assert!(read_bytes(&keyless_store, &blob_id, None).await.is_err());

    let path = storage.root.join("blobs").join(&blob_id[0..2]).join(&blob_id[2..4]).join(&blob_id);
    let original = storage.raw_bytes(&blob_id);
    let mut damaged = original.clone();
    damaged[HEADER_BYTES + 5] ^= 1;
    std::fs::write(&path, &damaged).unwrap();
    assert!(read_bytes(&store, &blob_id, None).await.is_err());

    let mut truncated = original;
    truncated.truncate(truncated.len() - 30);
    std::fs::write(&path, &truncated).unwrap();
    assert!(read_bytes(&store, &blob_id, None).await.is_err());
}
