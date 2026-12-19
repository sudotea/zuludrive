use std::sync::{Arc, RwLock};
use std::time::Duration;

use crate::clock::now_unix;
use crate::db::nodes::TrashExpiry;
use crate::db::{Database, nodes};
use crate::services::profile::preferences::PREFERENCES_KEY;
use crate::models::settings::ServerSettings;
use crate::services::files::trash::erase_subtree;
use crate::storage::BlobStore;

const PURGE_INTERVAL: Duration = Duration::from_secs(60 * 60);
const PURGE_BATCH_SIZE: i64 = 200;

pub fn spawn_trash_purge(settings: Arc<RwLock<ServerSettings>>, database: Database, blob_store: BlobStore) {
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(PURGE_INTERVAL);
        loop {
            interval.tick().await;
            let server_days = settings.read().expect("settings lock poisoned").trash_retention_days;
            match purge_once(&database, &blob_store, server_days).await {
                Ok(0) => {}
                Ok(removed) => tracing::info!(removed, "emptied old items from the trash"),
                Err(error) => tracing::warn!(error = ?error, "failed to empty old items from the trash"),
            }
        }
    });
}

async fn purge_once(database: &Database, blob_store: &BlobStore, server_days: Option<i64>) -> anyhow::Result<usize> {
    let expiry = TrashExpiry {
        now: now_unix(),
        server_days,
        preferences_key: PREFERENCES_KEY,
        limit: PURGE_BATCH_SIZE,
    };
    let mut removed = 0;
    loop {
        let expired = nodes::list_expired_trash(&database.reader, database.kind, &expiry).await?;
        if expired.is_empty() {
            return Ok(removed);
        }
        for node_id in &expired {
            erase_subtree(database, blob_store, node_id)
                .await
                .map_err(|error| anyhow::anyhow!("failed to erase {node_id}: {error}"))?;
            removed += 1;
        }
        if (expired.len() as i64) < PURGE_BATCH_SIZE {
            return Ok(removed);
        }
    }
}
