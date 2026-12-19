pub mod extract;
pub mod office;

use std::time::Duration;

use anyhow::anyhow;
use tokio::io::AsyncReadExt;
use tokio::sync::Notify;

use crate::clock::now_unix;
use crate::db::content_index::{self, PendingFile, STATUS_FAILED, STATUS_INDEXED, STATUS_SKIPPED};
use crate::state::AppState;
use extract::{MAX_SOURCE_BYTES, SourceKind};

const BATCH_SIZE: i64 = 20;
const IDLE_INTERVAL: Duration = Duration::from_secs(60);
const ERROR_PAUSE: Duration = Duration::from_secs(30);

#[derive(Default)]
pub struct ContentIndexer {
    wake: Notify,
}

pub fn nudge(state: &AppState) {
    state.content_indexer.wake.notify_one();
}

pub fn spawn(state: AppState) {
    tokio::spawn(async move {
        loop {
            let pause = match index_batch(&state).await {
                Ok(count) if count as i64 == BATCH_SIZE => continue,
                Ok(_) => IDLE_INTERVAL,
                Err(error) => {
                    tracing::warn!(error = format!("{error:#}"), "content indexing failed");
                    ERROR_PAUSE
                }
            };
            tokio::select! {
                _ = state.content_indexer.wake.notified() => {}
                _ = tokio::time::sleep(pause) => {}
            }
        }
    });
}

pub async fn index_batch(state: &AppState) -> anyhow::Result<usize> {
    if !state.settings().content_search_enabled {
        return Ok(0);
    }
    let pending = content_index::pending_files(&state.database.reader, BATCH_SIZE).await?;
    for file in &pending {
        index_file(state, file).await?;
    }
    Ok(pending.len())
}

async fn read_text(state: &AppState, file: &PendingFile, kind: SourceKind) -> anyhow::Result<String> {
    let reader = state.blob_store.open(&file.blob_id, None).await?;
    let mut bytes = Vec::new();
    reader.take(kind.read_limit()).read_to_end(&mut bytes).await?;
    tokio::task::spawn_blocking(move || extract::extract(kind, &bytes))
        .await
        .map_err(|_| anyhow!("text extraction stopped unexpectedly"))?
}

async fn index_file(state: &AppState, file: &PendingFile) -> anyhow::Result<()> {
    let database = &state.database.writer;
    let database_kind = state.database.kind;
    let kind = SourceKind::for_name(&file.name);
    let Some(kind) = kind.filter(|_| file.size_bytes.max(0) as u64 <= MAX_SOURCE_BYTES) else {
        content_index::save(database, database_kind, file, None, STATUS_SKIPPED, now_unix()).await?;
        return Ok(());
    };

    match read_text(state, file, kind).await {
        Ok(text) => content_index::save(database, database_kind, file, Some(&text), STATUS_INDEXED, now_unix()).await?,
        Err(error) => {
            tracing::debug!(file = %file.name, error = format!("{error:#}"), "could not read text from a file");
            content_index::save(database, database_kind, file, None, STATUS_FAILED, now_unix()).await?;
        }
    }
    Ok(())
}
