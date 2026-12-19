use std::path::{Path, PathBuf};
use std::sync::{Arc, RwLock};
use std::time::Duration;

use crate::clock::now_unix;
use crate::config::Config;
use crate::db::{Database, DatabaseKind, maintenance};
use crate::models::settings::ServerSettings;
use crate::services::maintenance::backup;

const CHECK_INTERVAL: Duration = Duration::from_secs(10 * 60);
const SECONDS_PER_HOUR: i64 = 3600;
const SCHEDULED_FOLDER: &str = "scheduled";
const PRE_UPGRADE_FOLDER: &str = "pre-upgrade";
const PRE_UPGRADE_BACKUPS_TO_KEEP: usize = 5;
const BACKUP_PREFIX: &str = "zuludrive-";

async fn backups_in(directory: &Path) -> Vec<(PathBuf, i64)> {
    let mut found = Vec::new();
    let Ok(mut entries) = tokio::fs::read_dir(directory).await else {
        return found;
    };
    while let Ok(Some(entry)) = entries.next_entry().await {
        let name = entry.file_name().to_string_lossy().into_owned();
        if !name.starts_with(BACKUP_PREFIX) {
            continue;
        }
        let modified_at = entry
            .metadata()
            .await
            .ok()
            .and_then(|metadata| metadata.modified().ok())
            .and_then(|modified| modified.duration_since(std::time::UNIX_EPOCH).ok())
            .map_or(0, |elapsed| elapsed.as_secs() as i64);
        found.push((entry.path(), modified_at));
    }
    found.sort_by_key(|(_, modified_at)| *modified_at);
    found
}

async fn remove_oldest(directory: &Path, keep: usize) {
    let existing = backups_in(directory).await;
    let excess = existing.len().saturating_sub(keep);
    for (path, _) in existing.into_iter().take(excess) {
        let result = if path.is_dir() {
            tokio::fs::remove_dir_all(&path).await
        } else {
            tokio::fs::remove_file(&path).await
        };
        if let Err(error) = result {
            tracing::warn!(%error, path = %path.display(), "failed to remove an old backup");
        }
    }
}

pub async fn backup_before_upgrade(config: &Config, database: &Database) -> anyhow::Result<()> {
    if database.kind == DatabaseKind::Postgres {
        return Ok(());
    }
    let Some(pending) = database.pending_migration_count().await? else {
        return Ok(());
    };
    if pending == 0 {
        return Ok(());
    }

    let directory = config.backups_dir().join(PRE_UPGRADE_FOLDER);
    tokio::fs::create_dir_all(&directory).await?;
    let destination = directory.join(format!("{BACKUP_PREFIX}{}.db", now_unix()));
    let destination_text = destination.to_string_lossy().into_owned();
    maintenance::backup_into(&database.writer, &destination_text).await?;
    tracing::info!(pending, path = %destination.display(), "backed up the database before upgrading it");
    remove_oldest(&directory, PRE_UPGRADE_BACKUPS_TO_KEEP).await;
    Ok(())
}

pub fn spawn_scheduled_backups(config: Arc<Config>, settings: Arc<RwLock<ServerSettings>>, database: Database) {
    tokio::spawn(async move {
        let directory = config.backups_dir().join(SCHEDULED_FOLDER);
        let mut interval = tokio::time::interval(CHECK_INTERVAL);
        loop {
            interval.tick().await;
            let (interval_hours, keep, include_files) = {
                let current = settings.read().expect("settings lock poisoned");
                (current.backup_interval_hours, current.backups_to_keep, current.backup_includes_files)
            };
            let Some(interval_hours) = interval_hours else {
                continue;
            };

            let newest = backups_in(&directory).await.last().map(|(_, modified_at)| *modified_at);
            let is_due = newest.is_none_or(|modified_at| now_unix() - modified_at >= interval_hours * SECONDS_PER_HOUR);
            if !is_due {
                continue;
            }

            if let Err(error) = tokio::fs::create_dir_all(&directory).await {
                tracing::warn!(%error, "failed to create the backup folder");
                continue;
            }
            match backup::create(&config, &database, &directory, include_files).await {
                Ok(summary) => {
                    tracing::info!(path = %summary.directory.display(), "scheduled backup finished");
                    remove_oldest(&directory, keep.max(1) as usize).await;
                }
                Err(error) => tracing::warn!(error = ?error, "scheduled backup failed"),
            }
        }
    });
}
