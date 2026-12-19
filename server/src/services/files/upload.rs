use std::fmt::Display;

use axum::body::Bytes;
use futures_util::{Stream, StreamExt};
use sha2::{Digest, Sha256};

use crate::clock::now_unix;
use crate::db::nodes::{self, CurrentVersionUpdate, NewNode};
use crate::db::versions::{self, NewVersion};
use crate::db::Database;
use crate::error::{AppError, AppResult};
use crate::hex::to_hex;
use crate::ids::new_id;
use crate::models::category::categorize;
use crate::models::node::{KIND_FILE, Node, Owner};
use crate::models::user::User;
use crate::services::files::access::{self, Access, FolderLocation, NodeRef};
use crate::services::files::naming::{
    NamePlan, OnConflict, WriteOutcome, map_unique_violation, plan_name, validate_name,
};
use crate::services::files::{encryption, file_types, quota};
use crate::services::files::{media_compression, quota_warnings};
use crate::services::{content_index, media_encoding};
use crate::services::virus_scan::{self, UploadToScan};
use crate::state::AppState;
use crate::storage::{BlobStore, PendingBlob};

pub struct UploadRequest {
    pub parent: NodeRef,
    pub name: String,
    pub on_conflict: OnConflict,
    pub declared_length: Option<u64>,
}

struct StoredBlob {
    blob_id: String,
    size_bytes: u64,
    sha256: String,
}

#[derive(Clone, Copy)]
enum LimitReason {
    Quota,
    MaxUploadSize,
}

#[derive(Clone, Copy)]
struct UploadLimit {
    max_bytes: u64,
    reason: LimitReason,
}

impl UploadLimit {
    fn error(&self) -> AppError {
        match self.reason {
            LimitReason::Quota => AppError::QuotaExceeded,
            LimitReason::MaxUploadSize => AppError::FileTooLarge,
        }
    }
}

pub async fn upload<S, E>(
    state: &AppState,
    user: &User,
    request: UploadRequest,
    body: S,
) -> AppResult<(Node, WriteOutcome)>
where
    S: Stream<Item = Result<Bytes, E>>,
    E: Display,
{
    let location = access::resolve_folder(&state.database, user, &request.parent, Access::Edit).await?;
    let target = UploadTarget {
        location: &location,
        created_by: &user.id,
        name: &request.name,
        on_conflict: request.on_conflict,
        declared_length: request.declared_length,
        max_file_bytes: None,
        from_public_link: false,
    };
    upload_into(state, target, body).await
}

pub struct UploadTarget<'a> {
    pub location: &'a FolderLocation,
    pub created_by: &'a str,
    pub name: &'a str,
    pub on_conflict: OnConflict,
    pub declared_length: Option<u64>,
    pub max_file_bytes: Option<u64>,
    pub from_public_link: bool,
}

pub async fn upload_into<S, E>(state: &AppState, target: UploadTarget<'_>, body: S) -> AppResult<(Node, WriteOutcome)>
where
    S: Stream<Item = Result<Bytes, E>>,
    E: Display,
{
    let name = validate_name(target.name)?;
    file_types::ensure_allowed(&state.settings().blocked_file_extensions, &name)?;
    let location = target.location;
    encryption::ensure_name_fits(&state.database, location, &name).await?;

    let plan = plan_name(&state.database, location, &name, false, target.on_conflict, None).await?;
    let (target_name, existing_file) = match plan {
        NamePlan::Use(available_name) => (available_name, None),
        NamePlan::Replace(existing) => (existing.name.clone(), Some(existing)),
        NamePlan::Skip(existing) => return Ok((existing, WriteOutcome::Skipped)),
    };

    let limit = upload_limit(state, &location.owner, target.max_file_bytes).await?;
    if let (Some(limit), Some(declared_length)) = (limit, target.declared_length) {
        if declared_length > limit.max_bytes {
            return Err(limit.error());
        }
    }

    let mut stored = receive_blob(&state.blob_store, body, limit).await?;
    let scan_request = UploadToScan {
        blob_id: &stored.blob_id,
        size_bytes: stored.size_bytes,
        file_name: &target_name,
        uploaded_by: target.created_by,
        from_public_link: target.from_public_link,
    };
    if let Err(error) = virus_scan::check_upload(state, scan_request).await {
        if let Err(cleanup_error) = state.blob_store.delete(&stored.blob_id).await {
            tracing::warn!(blob_id = %stored.blob_id, error = ?cleanup_error, "failed to remove a rejected upload");
        }
        return Err(error);
    }
    let mime = mime_guess::from_path(&target_name)
        .first_or_octet_stream()
        .essence_str()
        .to_string();
    if let Some(compressed) =
        media_compression::compress_upload(state, &mime, &stored.blob_id, stored.size_bytes).await
    {
        stored = StoredBlob {
            blob_id: compressed.blob_id,
            size_bytes: compressed.size_bytes,
            sha256: compressed.sha256,
        };
    }

    let saved = save_upload(
        &state.database,
        target.created_by,
        location,
        &target_name,
        existing_file.as_ref(),
        &stored,
        &mime,
    )
    .await;

    if saved.is_err() {
        if let Err(error) = state.blob_store.delete(&stored.blob_id).await {
            tracing::warn!(blob_id = %stored.blob_id, error = ?error, "failed to clean up blob");
        }
    } else {
        tokio::spawn(quota_warnings::check(state.clone(), location.owner.clone()));
        if let Ok((node, WriteOutcome::Created | WriteOutcome::Replaced)) = &saved {
            if let Some(version_id) = &node.current_version_id {
                media_encoding::enqueue(state, version_id, &node.name);
                content_index::nudge(state);
                crate::services::previews::worker::nudge(state);
            }
        }
    }

    saved
}

pub async fn ensure_fits(state: &AppState, owner: &Owner, size_bytes: u64) -> AppResult<()> {
    match upload_limit(state, owner, None).await? {
        Some(limit) if size_bytes > limit.max_bytes => Err(limit.error()),
        _ => Ok(()),
    }
}

async fn upload_limit(state: &AppState, owner: &Owner, max_file_bytes: Option<u64>) -> AppResult<Option<UploadLimit>> {
    let quota_limit = quota::remaining_bytes(&state.database, owner)
        .await?
        .map(|max_bytes| UploadLimit {
            max_bytes,
            reason: LimitReason::Quota,
        });

    let size_limits = [state.settings().max_upload_bytes, max_file_bytes]
        .into_iter()
        .flatten()
        .map(|max_bytes| UploadLimit {
            max_bytes,
            reason: LimitReason::MaxUploadSize,
        });

    Ok(size_limits
        .chain(quota_limit)
        .min_by_key(|limit| (limit.max_bytes, matches!(limit.reason, LimitReason::Quota))))
}

async fn receive_blob<S, E>(
    blob_store: &BlobStore,
    body: S,
    limit: Option<UploadLimit>,
) -> AppResult<StoredBlob>
where
    S: Stream<Item = Result<Bytes, E>>,
    E: Display,
{
    let mut pending = blob_store.begin().await?;

    match write_body(&mut pending, body, limit).await {
        Ok((size_bytes, sha256)) => {
            let blob_id = blob_store.commit(pending).await?;
            Ok(StoredBlob {
                blob_id,
                size_bytes,
                sha256,
            })
        }
        Err(error) => {
            blob_store.abort(pending).await;
            Err(error)
        }
    }
}

async fn write_body<S, E>(
    pending: &mut PendingBlob,
    body: S,
    limit: Option<UploadLimit>,
) -> AppResult<(u64, String)>
where
    S: Stream<Item = Result<Bytes, E>>,
    E: Display,
{
    let mut body = std::pin::pin!(body);
    let mut hasher = Sha256::new();
    let mut size_bytes: u64 = 0;

    while let Some(chunk) = body.next().await {
        let chunk = chunk
            .map_err(|error| AppError::Validation(format!("Upload was interrupted: {error}")))?;

        size_bytes += chunk.len() as u64;
        if let Some(limit) = limit {
            if size_bytes > limit.max_bytes {
                return Err(limit.error());
            }
        }

        hasher.update(&chunk);
        pending.write(&chunk).await?;
    }

    Ok((size_bytes, to_hex(&hasher.finalize())))
}

async fn save_upload(
    database: &Database,
    created_by: &str,
    location: &FolderLocation,
    name: &str,
    existing_file: Option<&Node>,
    stored: &StoredBlob,
    mime: &str,
) -> AppResult<(Node, WriteOutcome)> {
    let now = now_unix();
    let version_id = new_id();
    let category = categorize(name, mime);
    let size_bytes = stored.size_bytes as i64;
    let node_id = existing_file
        .map(|existing| existing.id.clone())
        .unwrap_or_else(new_id);

    let mut transaction = database.writer.begin().await?;

    if existing_file.is_none() {
        let new_node = NewNode {
            id: &node_id,
            owner: &location.owner,
            parent_id: location.parent_id.as_deref(),
            name,
            kind: KIND_FILE,
            category,
            current_version_id: Some(&version_id),
            size_bytes,
            mime: Some(mime),
            created_by,
            created_at: now,
        };
        nodes::insert(&mut *transaction, &new_node)
            .await
            .map_err(|error| map_unique_violation(error, name))?;
    }

    let new_version = NewVersion {
        id: &version_id,
        node_id: &node_id,
        blob_id: &stored.blob_id,
        size_bytes,
        sha256: &stored.sha256,
        mime: Some(mime),
        created_by,
        created_at: now,
    };
    versions::insert(&mut *transaction, &new_version).await?;

    if existing_file.is_some() {
        let update = CurrentVersionUpdate {
            version_id: &version_id,
            size_bytes,
            mime,
            category,
        };
        nodes::update_current_version(&mut *transaction, &node_id, &update, now).await?;
    }

    transaction.commit().await?;

    let node = access::reload_node(database, &node_id).await?;
    let outcome = if existing_file.is_some() {
        WriteOutcome::Replaced
    } else {
        WriteOutcome::Created
    };
    Ok((node, outcome))
}
