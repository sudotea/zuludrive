use std::time::Duration;

use crate::db::previews::OrphanedPreview;
use crate::db::{Database, previews};
use crate::storage::BlobStore;

const SWEEP_INTERVAL: Duration = Duration::from_secs(60 * 60);
const SWEEP_BATCH_SIZE: i64 = 500;

async fn remove(database: &Database, blob_store: &BlobStore, batch: &[OrphanedPreview]) -> anyhow::Result<usize> {
    let mut removed = 0;
    for preview in batch {
        if let Some(blob_id) = &preview.blob_id {
            if let Err(error) = blob_store.delete(blob_id).await {
                tracing::warn!(%error, blob_id, "failed to delete an old preview");
                continue;
            }
        }
        previews::delete(&database.writer, &preview.version_id, &preview.size).await?;
        removed += 1;
    }
    Ok(removed)
}

async fn sweep(database: &Database, blob_store: &BlobStore) -> anyhow::Result<usize> {
    let orphaned = previews::list_orphaned(&database.reader, SWEEP_BATCH_SIZE).await?;
    remove(database, blob_store, &orphaned).await
}

pub fn spawn_clear_all(database: Database, blob_store: BlobStore) {
    tokio::spawn(async move {
        let mut total_removed = 0;
        loop {
            let batch = match previews::list_any(&database.writer, SWEEP_BATCH_SIZE).await {
                Ok(batch) => batch,
                Err(error) => {
                    tracing::warn!(%error, "failed to list previews to clear");
                    return;
                }
            };
            if batch.is_empty() {
                break;
            }
            match remove(&database, &blob_store, &batch).await {
                Ok(0) => break,
                Ok(removed) => total_removed += removed,
                Err(error) => {
                    tracing::warn!(%error, "failed to clear previews");
                    return;
                }
            }
        }
        tracing::info!(total_removed, "cleared all previews");
    });
}

pub fn spawn_orphan_sweeper(database: Database, blob_store: BlobStore) {
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(SWEEP_INTERVAL);
        loop {
            interval.tick().await;
            match sweep(&database, &blob_store).await {
                Ok(0) => {}
                Ok(removed) => tracing::debug!(removed, "removed previews of deleted versions"),
                Err(error) => tracing::warn!(%error, "preview sweep failed"),
            }
        }
    });
}
