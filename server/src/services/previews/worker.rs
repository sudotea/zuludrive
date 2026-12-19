use std::time::Duration;

use crate::clock::now_unix;
use crate::db::{previews, versions};
use crate::error::AppError;
use crate::services::previews::sources::{self, AvailableTools};
use crate::services::previews::{PreviewSize, thumbnail};
use crate::state::AppState;

const BATCH_SIZE: i64 = 10;
const IDLE_INTERVAL: Duration = Duration::from_secs(120);
const ERROR_PAUSE: Duration = Duration::from_secs(60);

pub fn nudge(state: &AppState) {
    state.previews.wake.notify_one();
}

pub fn spawn(state: AppState) {
    tokio::spawn(async move {
        loop {
            let pause = match make_missing_previews(&state).await {
                Ok(count) if count as i64 == BATCH_SIZE => continue,
                Ok(_) => IDLE_INTERVAL,
                Err(error) => {
                    tracing::warn!(error = format!("{error:#}"), "background previews failed");
                    ERROR_PAUSE
                }
            };
            tokio::select! {
                _ = state.previews.wake.notified() => {}
                _ = tokio::time::sleep(pause) => {}
            }
        }
    });
}

pub async fn make_missing_previews(state: &AppState) -> anyhow::Result<usize> {
    let settings = state.settings();
    let candidates = sources::candidate_types(&settings, &AvailableTools::of(state));
    let missing = previews::list_missing(
        &state.database.reader,
        &candidates.mimes,
        &candidates.mime_prefixes,
        sources::size_limit_bytes(&settings),
        BATCH_SIZE,
    )
    .await?;

    for entry in &missing {
        let Some(version) = versions::find_for_node(&state.database.reader, &entry.node_id, &entry.version_id).await? else {
            continue;
        };
        if sources::detect_for_version(state, &version).is_none() {
            previews::insert_failed(&state.database.writer, &version.id, "small", "not previewable", now_unix()).await?;
            continue;
        }
        match thumbnail(state, &version, PreviewSize::Small).await {
            Ok(_) | Err(AppError::NotFound) => {}
            Err(error) => return Err(anyhow::anyhow!("could not make a preview: {error}")),
        }
    }
    Ok(missing.len())
}
