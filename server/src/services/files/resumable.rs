use std::io::SeekFrom;
use std::path::PathBuf;
use std::time::Duration;

use axum::body::Bytes;
use futures_util::{Stream, StreamExt};
use serde::{Deserialize, Serialize};
use tokio::fs::{File, OpenOptions};
use tokio::io::{AsyncSeekExt, AsyncWriteExt};
use tokio_util::io::ReaderStream;

use crate::clock::now_unix;
use crate::config::Config;
use crate::db::uploads::{self, NewUpload, UploadRecord};
use crate::db::Database;
use crate::error::{AppError, AppResult};
use crate::ids::{is_valid_id, new_id};
use crate::models::node::Node;
use crate::models::user::User;
use crate::services::files::access::{self, Access, NodeRef};
use crate::services::files::{encryption, file_types};
use crate::services::files::naming::{OnConflict, WriteOutcome, validate_name};
use crate::services::files::upload::{self, UploadTarget};
use crate::state::AppState;

const UPLOAD_LIFETIME_SECONDS: i64 = 24 * 60 * 60;
const SWEEP_INTERVAL: Duration = Duration::from_secs(60 * 60);

#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct CreateUpload {
    pub parent: String,
    pub name: String,
    pub size_bytes: u64,
    #[serde(default)]
    pub on_conflict: OnConflict,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct UploadProgress {
    pub id: String,
    pub offset: u64,
    pub size_bytes: u64,
}

fn temp_path(config: &Config, upload_id: &str) -> PathBuf {
    config.temp_dir().join(format!("resumable-{upload_id}.part"))
}

fn progress(record: &UploadRecord) -> UploadProgress {
    UploadProgress {
        id: record.id.clone(),
        offset: record.received_bytes.max(0) as u64,
        size_bytes: record.total_bytes.unwrap_or(0).max(0) as u64,
    }
}

async fn find(state: &AppState, user: &User, upload_id: &str) -> AppResult<UploadRecord> {
    if !is_valid_id(upload_id) {
        return Err(AppError::NotFound);
    }
    let record = uploads::find_owned(&state.database.reader, upload_id, &user.id)
        .await?
        .ok_or(AppError::NotFound)?;
    if record.expires_at < now_unix() {
        return Err(AppError::NotFound);
    }
    Ok(record)
}

pub async fn create(state: &AppState, user: &User, request: CreateUpload) -> AppResult<UploadProgress> {
    let name = validate_name(&request.name)?;
    file_types::ensure_allowed(&state.settings().blocked_file_extensions, &name)?;
    let parent = NodeRef::parse(&request.parent)?;
    let location = access::resolve_folder(&state.database, user, &parent, Access::Edit).await?;
    encryption::ensure_name_fits(&state.database, &location, &name).await?;
    upload::ensure_fits(state, &location.owner, request.size_bytes).await?;

    let upload_id = new_id();
    File::create(temp_path(&state.config, &upload_id)).await?;
    let now = now_unix();
    uploads::insert(
        &state.database.writer,
        &NewUpload {
            id: &upload_id,
            user_id: &user.id,
            name: &name,
            target: &request.parent,
            on_conflict: request.on_conflict.as_str(),
            total_bytes: request.size_bytes as i64,
            created_at: now,
            expires_at: now + UPLOAD_LIFETIME_SECONDS,
        },
    )
    .await?;

    Ok(UploadProgress {
        id: upload_id,
        offset: 0,
        size_bytes: request.size_bytes,
    })
}

pub async fn status(state: &AppState, user: &User, upload_id: &str) -> AppResult<UploadProgress> {
    Ok(progress(&find(state, user, upload_id).await?))
}

pub async fn append<S, E>(state: &AppState, user: &User, upload_id: &str, offset: u64, body: S) -> AppResult<UploadProgress>
where
    S: Stream<Item = Result<Bytes, E>>,
    E: std::fmt::Display,
{
    let record = find(state, user, upload_id).await?;
    let received = record.received_bytes.max(0) as u64;
    let total = record.total_bytes.unwrap_or(0).max(0) as u64;
    if offset != received {
        return Err(AppError::Conflict(format!("The server has {received} bytes of this upload")));
    }

    let mut file = OpenOptions::new().write(true).open(temp_path(&state.config, upload_id)).await?;
    file.seek(SeekFrom::Start(offset)).await?;
    let mut position = offset;
    let mut body = std::pin::pin!(body);
    while let Some(chunk) = body.next().await {
        let chunk = chunk.map_err(|error| AppError::Validation(format!("Upload was interrupted: {error}")))?;
        if position + chunk.len() as u64 > total {
            return Err(AppError::Validation("More data was sent than the upload size".to_string()));
        }
        file.write_all(&chunk).await?;
        position += chunk.len() as u64;
    }
    file.flush().await?;

    let advanced = uploads::advance(
        &state.database.writer,
        upload_id,
        received as i64,
        position as i64,
        now_unix() + UPLOAD_LIFETIME_SECONDS,
    )
    .await?;
    if !advanced {
        return Err(AppError::Conflict("Another request changed this upload at the same time".to_string()));
    }
    Ok(UploadProgress {
        id: upload_id.to_string(),
        offset: position,
        size_bytes: total,
    })
}

pub async fn finish(
    state: &AppState,
    user: &User,
    upload_id: &str,
    on_conflict: Option<OnConflict>,
) -> AppResult<(Node, WriteOutcome)> {
    let record = find(state, user, upload_id).await?;
    if record.received_bytes != record.total_bytes.unwrap_or(0) {
        return Err(AppError::Validation("The upload is not complete yet".to_string()));
    }
    let parent = NodeRef::parse(&record.target)?;
    let location = access::resolve_folder(&state.database, user, &parent, Access::Edit).await?;

    let path = temp_path(&state.config, upload_id);
    let reader = File::open(&path).await?;
    let target = UploadTarget {
        location: &location,
        created_by: &user.id,
        name: &record.name,
        on_conflict: on_conflict.unwrap_or_else(|| OnConflict::parse(&record.on_conflict)),
        declared_length: record.total_bytes.map(|bytes| bytes as u64),
        max_file_bytes: None,
        from_public_link: false,
    };
    let result = upload::upload_into(state, target, ReaderStream::new(reader)).await;

    if !matches!(result, Err(AppError::NameTaken(_))) {
        uploads::delete(&state.database.writer, upload_id).await?;
        let _ = tokio::fs::remove_file(&path).await;
    }
    result
}

pub async fn cancel(state: &AppState, user: &User, upload_id: &str) -> AppResult<()> {
    find(state, user, upload_id).await?;
    uploads::delete(&state.database.writer, upload_id).await?;
    let _ = tokio::fs::remove_file(temp_path(&state.config, upload_id)).await;
    Ok(())
}

pub fn spawn_sweeper(database: Database, config: std::sync::Arc<Config>) {
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(SWEEP_INTERVAL);
        loop {
            interval.tick().await;
            let expired = match uploads::list_expired(&database.reader, now_unix()).await {
                Ok(expired) => expired,
                Err(error) => {
                    tracing::warn!(%error, "failed to list expired uploads");
                    continue;
                }
            };
            for upload_id in expired {
                let _ = tokio::fs::remove_file(temp_path(&config, &upload_id)).await;
                if let Err(error) = uploads::delete(&database.writer, &upload_id).await {
                    tracing::warn!(%error, "failed to remove an expired upload");
                }
            }
        }
    });
}
