use std::path::{Path, PathBuf};

use tokio::io::AsyncReadExt;

use crate::auth::secret_key::SecretKey;
use crate::clock::now_unix;
use crate::config::Config;
use crate::db::Database;
use crate::db::users::{self, NewUser};
use crate::ids::{new_blob_id, new_id};
use crate::server::open_database;
use crate::services::maintenance::backup;
use crate::storage;

const SECRET_CONTEXT: &str = "backup-test";
const SECRET_TEXT: &[u8] = b"kept across a restore";
const FILE_CONTENTS: &[u8] = b"Quarterly report, final version";

struct TestFolder {
    root: PathBuf,
}

impl TestFolder {
    fn new() -> Self {
        Self {
            root: std::env::temp_dir().join(format!("zuludrive-backup-test-{}", new_blob_id())),
        }
    }

    fn config(&self, name: &str) -> Config {
        Config {
            data_dir: self.root.join(name),
            ..Config::default()
        }
    }

    fn backups(&self) -> PathBuf {
        self.root.join("backups")
    }
}

impl Drop for TestFolder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

async fn add_user(database: &Database, email: &str) {
    let user = NewUser {
        id: &new_id(),
        email,
        display_name: email,
        password_hash: None,
        is_admin: false,
        quota_bytes: None,
        created_at: now_unix(),
    };
    users::insert(&database.writer, &user).await.unwrap();
}

async fn user_emails(database: &Database) -> Vec<String> {
    sqlx::query_scalar("SELECT email FROM users ORDER BY email")
        .fetch_all(&database.reader)
        .await
        .unwrap()
}

async fn store_file(config: &Config, contents: &[u8]) -> String {
    let store = storage::local_store(config);
    let mut pending = store.begin().await.unwrap();
    pending.write(contents).await.unwrap();
    store.commit(pending).await.unwrap()
}

async fn read_file(config: &Config, blob_id: &str) -> Vec<u8> {
    let store = storage::local_store(config);
    let mut reader = store.open(blob_id, None).await.unwrap();
    let mut contents = Vec::new();
    reader.read_to_end(&mut contents).await.unwrap();
    contents
}

async fn encrypt_with_key_of(config: &Config) -> String {
    let key = SecretKey::load_or_create(&config.secret_key_path()).await.unwrap();
    key.encrypt(SECRET_TEXT, SECRET_CONTEXT).unwrap()
}

async fn decrypt_with_key_of(config: &Config, encrypted: &str) -> Vec<u8> {
    let key = SecretKey::load_or_create(&config.secret_key_path()).await.unwrap();
    key.decrypt(encrypted, SECRET_CONTEXT).unwrap()
}

async fn prepare_source(source: &Config) -> (String, String) {
    let database = open_database(source).await.unwrap();
    add_user(&database, "ann@example.com").await;
    add_user(&database, "ben@example.com").await;
    database.close().await;
    let blob_id = store_file(source, FILE_CONTENTS).await;
    let encrypted = encrypt_with_key_of(source).await;
    (blob_id, encrypted)
}

async fn create_backup(source: &Config, destination: &Path, include_files: bool) -> PathBuf {
    let database = open_database(source).await.unwrap();
    let summary = backup::create(source, &database, destination, include_files).await.unwrap();
    database.close().await;
    summary.directory
}

#[tokio::test]
async fn backup_and_restore_bring_back_the_same_data() {
    let folder = TestFolder::new();
    let source = folder.config("source");
    let (blob_id, encrypted) = prepare_source(&source).await;
    let backup_directory = create_backup(&source, &folder.backups(), true).await;

    let target = folder.config("target");
    let restored = backup::restore(&target, &backup_directory, false).await.unwrap();
    assert_eq!(restored.file_count, 1);

    let database = open_database(&target).await.unwrap();
    assert_eq!(user_emails(&database).await, vec!["ann@example.com", "ben@example.com"]);
    database.close().await;

    assert_eq!(read_file(&target, &blob_id).await, FILE_CONTENTS);
    assert_eq!(decrypt_with_key_of(&target, &encrypted).await, SECRET_TEXT);
}

#[tokio::test]
async fn restore_refuses_to_overwrite_without_replace() {
    let folder = TestFolder::new();
    let source = folder.config("source");
    prepare_source(&source).await;
    let backup_directory = create_backup(&source, &folder.backups(), false).await;

    let target = folder.config("target");
    backup::restore(&target, &backup_directory, false).await.unwrap();
    assert!(backup::restore(&target, &backup_directory, false).await.is_err());
    assert!(backup::restore(&target, &backup_directory, true).await.is_ok());
}

#[tokio::test]
async fn database_only_backups_leave_files_out() {
    let folder = TestFolder::new();
    let source = folder.config("source");
    prepare_source(&source).await;
    let backup_directory = create_backup(&source, &folder.backups(), false).await;

    let manifest = backup::read_manifest(&backup_directory).await.unwrap();
    assert!(!manifest.includes_files);

    let target = folder.config("target");
    let restored = backup::restore(&target, &backup_directory, false).await.unwrap();
    assert_eq!(restored.file_count, 0);

    let database = open_database(&target).await.unwrap();
    assert_eq!(user_emails(&database).await.len(), 2);
    database.close().await;
}

#[tokio::test]
async fn folders_without_a_manifest_are_not_backups() {
    let folder = TestFolder::new();
    let not_a_backup = folder.root.join("random");
    std::fs::create_dir_all(&not_a_backup).unwrap();
    let target = folder.config("target");
    assert!(backup::restore(&target, &not_a_backup, false).await.is_err());
}
