use std::sync::{Arc, RwLock};
use std::time::Duration;

use crate::clock::now_unix;
use crate::models::settings::ServerSettings;
use crate::db::{Database, versions};
use crate::services::files::trash::remove_unreferenced_blobs;
use crate::storage::BlobStore;

const PRUNE_INTERVAL: Duration = Duration::from_secs(60 * 60);
const PRUNE_BATCH_SIZE: i64 = 500;
const SECONDS_PER_DAY: i64 = 86_400;

pub fn spawn_version_pruning(settings: Arc<RwLock<ServerSettings>>, database: Database, blob_store: BlobStore) {
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(PRUNE_INTERVAL);
        loop {
            interval.tick().await;
            let (retention_days, retention_count) = {
                let current = settings.read().expect("settings lock poisoned");
                (current.version_retention_days, current.version_retention_count)
            };
            if retention_days.is_none() && retention_count.is_none() {
                continue;
            }
            if let Err(error) = prune_once(&database, &blob_store, retention_days, retention_count).await {
                tracing::warn!(error = ?error, "failed to prune old file versions");
            }
        }
    });
}

async fn prune_once(
    database: &Database,
    blob_store: &BlobStore,
    retention_days: Option<i64>,
    retention_count: Option<i64>,
) -> anyhow::Result<()> {
    let created_before = retention_days.map(|days| now_unix() - days * SECONDS_PER_DAY);

    loop {
        let expired =
            versions::find_expired(&database.reader, created_before, retention_count, PRUNE_BATCH_SIZE).await?;
        if expired.is_empty() {
            return Ok(());
        }

        let mut blob_ids = Vec::with_capacity(expired.len());
        for version in &expired {
            versions::delete(&database.writer, &version.id).await?;
            blob_ids.push(version.blob_id.clone());
        }
        remove_unreferenced_blobs(database, blob_store, &blob_ids).await;
        tracing::debug!(removed = expired.len(), "pruned old file versions");

        if (expired.len() as i64) < PRUNE_BATCH_SIZE {
            return Ok(());
        }
    }
}
