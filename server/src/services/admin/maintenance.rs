use std::path::{Path, PathBuf};

use serde::Serialize;

use crate::error::{AppError, AppResult};
use crate::services::maintenance::{backup, fsck};
use crate::state::AppState;

const MAX_LISTED_MISSING: usize = 20;
const MANUAL_FOLDER: &str = "manual";
const BACKUP_FOLDERS: [&str; 3] = ["manual", "scheduled", "pre-upgrade"];
const BACKUP_PREFIX: &str = "zuludrive-";

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct FsckSummary {
    pub stored_file_count: usize,
    pub unused_file_count: usize,
    pub unused_bytes: u64,
    pub missing_files: Vec<String>,
    pub missing_count: usize,
    pub old_upload_count: usize,
    pub removed_unused_count: usize,
    pub removed_upload_count: usize,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct BackupEntry {
    pub kind: &'static str,
    pub name: String,
    pub created_at: i64,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct BackupResult {
    pub directory: String,
    pub file_count: usize,
    pub byte_count: u64,
}

pub async fn check_storage(state: &AppState, repair: bool) -> AppResult<FsckSummary> {
    let report = fsck::run(&state.database, &state.blob_store, repair).await?;
    let missing_count = report.missing_versions.len() + report.missing_other_blob_ids.len();
    Ok(FsckSummary {
        stored_file_count: report.stored_blob_count,
        unused_file_count: report.orphaned_blob_ids.len(),
        unused_bytes: report.orphaned_bytes,
        missing_files: report
            .missing_versions
            .iter()
            .take(MAX_LISTED_MISSING)
            .map(|version| version.node_name.clone())
            .collect(),
        missing_count,
        old_upload_count: report.stale_temporary_count,
        removed_unused_count: report.removed_orphan_count,
        removed_upload_count: report.removed_temporary_count,
    })
}

pub async fn back_up_now(state: &AppState) -> AppResult<BackupResult> {
    let directory = state.config.backups_dir().join(MANUAL_FOLDER);
    tokio::fs::create_dir_all(&directory).await?;
    let include_files = state.settings().backup_includes_files;
    let summary = backup::create(&state.config, &state.database, &directory, include_files).await?;
    Ok(BackupResult {
        directory: summary.directory.display().to_string(),
        file_count: summary.files.file_count,
        byte_count: summary.files.byte_count,
    })
}

async fn list_folder(kind: &'static str, directory: &Path, entries: &mut Vec<BackupEntry>) {
    let Ok(mut items) = tokio::fs::read_dir(directory).await else {
        return;
    };
    while let Ok(Some(item)) = items.next_entry().await {
        let name = item.file_name().to_string_lossy().into_owned();
        if !name.starts_with(BACKUP_PREFIX) {
            continue;
        }
        let created_at = item
            .metadata()
            .await
            .ok()
            .and_then(|metadata| metadata.modified().ok())
            .and_then(|modified| modified.duration_since(std::time::UNIX_EPOCH).ok())
            .map_or(0, |elapsed| elapsed.as_secs() as i64);
        entries.push(BackupEntry { kind, name, created_at });
    }
}

pub fn is_valid_backup_name(name: &str) -> bool {
    name.starts_with(BACKUP_PREFIX)
        && name
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || matches!(character, '-' | '_' | '.'))
        && !name.contains("..")
}

pub async fn backup_folder(state: &AppState, kind: &str, name: &str) -> AppResult<PathBuf> {
    if !BACKUP_FOLDERS.contains(&kind) || !is_valid_backup_name(name) {
        return Err(AppError::NotFound);
    }
    let folder = state.config.backups_dir().join(kind).join(name);
    match tokio::fs::metadata(&folder).await {
        Ok(metadata) if metadata.is_dir() => Ok(folder),
        _ => Err(AppError::NotFound),
    }
}

pub async fn list_backups(state: &AppState) -> Vec<BackupEntry> {
    let root = state.config.backups_dir();
    let mut entries = Vec::new();
    for folder in BACKUP_FOLDERS {
        list_folder(folder, &root.join(folder), &mut entries).await;
    }
    entries.sort_by(|left, right| right.created_at.cmp(&left.created_at));
    entries
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_backup_folder_names_are_accepted() {
        assert!(is_valid_backup_name("zuludrive-20261216-060538"));
        assert!(!is_valid_backup_name("../secret.key"));
        assert!(!is_valid_backup_name("zuludrive-../../etc"));
        assert!(!is_valid_backup_name("other-folder"));
    }
}
