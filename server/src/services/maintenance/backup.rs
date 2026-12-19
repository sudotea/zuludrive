use std::path::{Path, PathBuf};

use anyhow::{Context, bail};
use serde::{Deserialize, Serialize};

use crate::clock::now_unix;
use crate::config::{Config, StorageKind};
use crate::db::{Database, DatabaseKind, maintenance};

const DATABASE_FILE_NAME: &str = "zuludrive.db";
const SECRET_KEY_FILE_NAME: &str = "secret.key";
const BLOBS_DIRECTORY_NAME: &str = "blobs";
const MANIFEST_FILE_NAME: &str = "backup.json";
const DATABASE_SIDE_FILES: [&str; 2] = ["-wal", "-shm"];

#[derive(Debug, Serialize, Deserialize)]
pub struct BackupManifest {
    pub created_at: i64,
    pub server_version: String,
    pub includes_files: bool,
}

#[derive(Debug, Default)]
pub struct CopySummary {
    pub file_count: usize,
    pub byte_count: u64,
}

pub struct BackupSummary {
    pub directory: PathBuf,
    pub files: CopySummary,
}

fn timestamp_label() -> String {
    let now = time::OffsetDateTime::now_utc();
    format!(
        "{:04}{:02}{:02}-{:02}{:02}{:02}",
        now.year(),
        u8::from(now.month()),
        now.day(),
        now.hour(),
        now.minute(),
        now.second()
    )
}

async fn copy_tree(source: &Path, destination: &Path) -> anyhow::Result<CopySummary> {
    let mut summary = CopySummary::default();
    let mut pending = vec![(source.to_path_buf(), destination.to_path_buf())];

    while let Some((from_directory, to_directory)) = pending.pop() {
        tokio::fs::create_dir_all(&to_directory).await?;
        let mut entries = match tokio::fs::read_dir(&from_directory).await {
            Ok(entries) => entries,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
            Err(error) => return Err(error).with_context(|| format!("failed to read {}", from_directory.display())),
        };
        while let Some(entry) = entries.next_entry().await? {
            let target = to_directory.join(entry.file_name());
            if entry.file_type().await?.is_dir() {
                pending.push((entry.path(), target));
            } else {
                summary.byte_count += tokio::fs::copy(entry.path(), &target)
                    .await
                    .with_context(|| format!("failed to copy {}", entry.path().display()))?;
                summary.file_count += 1;
            }
        }
    }
    Ok(summary)
}

async fn copy_if_present(source: &Path, destination: &Path) -> anyhow::Result<bool> {
    match tokio::fs::copy(source, destination).await {
        Ok(_) => Ok(true),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(error).with_context(|| format!("failed to copy {}", source.display())),
    }
}

pub async fn create(config: &Config, database: &Database, destination_root: &Path, include_files: bool) -> anyhow::Result<BackupSummary> {
    let directory = destination_root.join(format!("zuludrive-backup-{}", timestamp_label()));
    if tokio::fs::try_exists(&directory).await? {
        bail!("{} already exists", directory.display());
    }
    tokio::fs::create_dir_all(&directory)
        .await
        .with_context(|| format!("failed to create {}", directory.display()))?;

    if database.kind == DatabaseKind::Sqlite {
        let database_copy = directory.join(DATABASE_FILE_NAME);
        let database_copy_text = database_copy.to_str().context("backup path is not valid text")?;
        maintenance::backup_into(&database.writer, database_copy_text)
            .await
            .context("failed to copy the database")?;
    }

    copy_if_present(&config.secret_key_path(), &directory.join(SECRET_KEY_FILE_NAME)).await?;

    let include_files = include_files && config.storage.kind == StorageKind::Local;
    let files = if include_files {
        copy_tree(&config.blobs_dir(), &directory.join(BLOBS_DIRECTORY_NAME)).await?
    } else {
        CopySummary::default()
    };

    let manifest = BackupManifest {
        created_at: now_unix(),
        server_version: env!("CARGO_PKG_VERSION").to_string(),
        includes_files: include_files,
    };
    tokio::fs::write(directory.join(MANIFEST_FILE_NAME), serde_json::to_vec_pretty(&manifest)?).await?;

    Ok(BackupSummary { directory, files })
}

pub async fn read_manifest(backup_directory: &Path) -> anyhow::Result<BackupManifest> {
    let manifest_path = backup_directory.join(MANIFEST_FILE_NAME);
    let contents = tokio::fs::read(&manifest_path)
        .await
        .with_context(|| format!("{} is not a ZuluDrive backup (no {MANIFEST_FILE_NAME})", backup_directory.display()))?;
    Ok(serde_json::from_slice(&contents)?)
}

pub async fn restore(config: &Config, backup_directory: &Path, replace_existing: bool) -> anyhow::Result<CopySummary> {
    let manifest = read_manifest(backup_directory).await?;
    let backup_database = backup_directory.join(DATABASE_FILE_NAME);
    let backup_has_database = tokio::fs::try_exists(&backup_database).await?;
    let uses_postgres = config.database.postgres_url().is_some();
    if uses_postgres && backup_has_database {
        bail!("this backup holds a SQLite database, but ZuluDrive is set to use PostgreSQL");
    }
    if !uses_postgres && !backup_has_database {
        bail!("the backup has no {DATABASE_FILE_NAME}");
    }

    tokio::fs::create_dir_all(&config.data_dir).await?;
    if backup_has_database {
        restore_sqlite_database(config, &backup_database, replace_existing).await?;
    }
    copy_if_present(&backup_directory.join(SECRET_KEY_FILE_NAME), &config.secret_key_path()).await?;

    if manifest.includes_files {
        copy_tree(&backup_directory.join(BLOBS_DIRECTORY_NAME), &config.blobs_dir()).await
    } else {
        Ok(CopySummary::default())
    }
}

async fn restore_sqlite_database(config: &Config, backup_database: &Path, replace_existing: bool) -> anyhow::Result<()> {
    let database_path = config.database_path();
    if tokio::fs::try_exists(&database_path).await? && !replace_existing {
        bail!(
            "{} already exists. Stop the server and run again with --replace to overwrite it.",
            database_path.display()
        );
    }

    for suffix in DATABASE_SIDE_FILES {
        let side_file = PathBuf::from(format!("{}{suffix}", database_path.display()));
        if let Err(error) = tokio::fs::remove_file(&side_file).await {
            if error.kind() != std::io::ErrorKind::NotFound {
                return Err(error).with_context(|| format!("failed to remove {}", side_file.display()));
            }
        }
    }
    tokio::fs::copy(backup_database, &database_path)
        .await
        .context("failed to restore the database")?;
    Ok(())
}
