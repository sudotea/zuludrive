use serde::Serialize;

use crate::clock::now_unix;
use crate::db::nodes::{self, CurrentVersionUpdate};
use crate::db::versions::{self, NewVersion};
use crate::db::Database;
use crate::error::{AppError, AppResult};
use crate::ids::new_id;
use crate::models::category::categorize;
use crate::models::node::Node;
use crate::models::user::{User, avatar_url};
use crate::models::version::FileVersion;
use crate::services::files::access::{self, Access};
use crate::services::files::trash::remove_unreferenced_blobs;
use crate::storage::BlobStore;

const DEFAULT_MIME: &str = "application/octet-stream";

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct VersionView {
    pub id: String,
    pub size_bytes: i64,
    pub sha256: String,
    pub mime: Option<String>,
    pub keep_forever: bool,
    pub created_at: i64,
    pub created_by_name: Option<String>,
    pub created_by_avatar_url: Option<String>,
    pub label: Option<String>,
    pub is_current: bool,
}

async fn load_file(database: &Database, user: &User, file_id: &str, access_level: Access) -> AppResult<Node> {
    let node = access::load_node(database, user, file_id, access_level).await?;
    if !node.is_file() {
        return Err(AppError::Validation("Only files have versions".to_string()));
    }
    Ok(node)
}

async fn load_version(database: &Database, file: &Node, version_id: &str) -> AppResult<FileVersion> {
    versions::find_for_node(&database.reader, &file.id, version_id)
        .await?
        .ok_or(AppError::NotFound)
}

pub async fn list(database: &Database, user: &User, file_id: &str) -> AppResult<Vec<VersionView>> {
    let file = load_file(database, user, file_id, Access::View).await?;
    let rows = versions::list_for_node(&database.reader, &file.id).await?;
    let current_version_id = file.current_version_id.as_deref();

    Ok(rows
        .into_iter()
        .map(|row| VersionView {
            is_current: current_version_id == Some(row.id.as_str()),
            id: row.id,
            size_bytes: row.size_bytes,
            sha256: row.sha256,
            mime: row.mime,
            keep_forever: row.keep_forever,
            created_at: row.created_at,
            created_by_avatar_url: row
                .created_by
                .as_deref()
                .and_then(|user_id| avatar_url(user_id, row.created_by_avatar_blob_id.as_deref())),
            created_by_name: row.created_by_name,
            label: row.label,
        })
        .collect())
}

pub async fn restore(database: &Database, user: &User, file_id: &str, version_id: &str) -> AppResult<Node> {
    let file = load_file(database, user, file_id, Access::Edit).await?;
    let source = load_version(database, &file, version_id).await?;

    if file.current_version_id.as_deref() == Some(source.id.as_str()) {
        return Ok(file);
    }

    let now = now_unix();
    let restored_version_id = new_id();
    let mime = source.mime.clone().unwrap_or_else(|| DEFAULT_MIME.to_string());
    let category = categorize(&file.name, &mime);

    let mut transaction = database.writer.begin().await?;
    let restored_version = NewVersion {
        id: &restored_version_id,
        node_id: &file.id,
        blob_id: &source.blob_id,
        size_bytes: source.size_bytes,
        sha256: &source.sha256,
        mime: Some(&mime),
        created_by: &user.id,
        created_at: now,
    };
    versions::insert(&mut *transaction, &restored_version).await?;

    let update = CurrentVersionUpdate {
        version_id: &restored_version_id,
        size_bytes: source.size_bytes,
        mime: &mime,
        category,
    };
    nodes::update_current_version(&mut *transaction, &file.id, &update, now).await?;
    transaction.commit().await?;

    access::reload_node(database, &file.id).await
}

const MAX_LABEL_CHARACTERS: usize = 100;

pub async fn set_label(database: &Database, user: &User, file_id: &str, version_id: &str, label: &str) -> AppResult<()> {
    let file = load_file(database, user, file_id, Access::Edit).await?;
    let version = load_version(database, &file, version_id).await?;
    let trimmed = label.trim();
    if trimmed.chars().count() > MAX_LABEL_CHARACTERS {
        return Err(AppError::Validation(format!(
            "Version names can be at most {MAX_LABEL_CHARACTERS} characters"
        )));
    }
    let stored = (!trimmed.is_empty()).then_some(trimmed);
    versions::set_label(&database.writer, &version.id, stored).await?;
    Ok(())
}

pub async fn set_keep_forever(
    database: &Database,
    user: &User,
    file_id: &str,
    version_id: &str,
    keep_forever: bool,
) -> AppResult<()> {
    let file = load_file(database, user, file_id, Access::Edit).await?;
    let version = load_version(database, &file, version_id).await?;
    versions::set_keep_forever(&database.writer, &version.id, keep_forever).await?;
    Ok(())
}

pub async fn delete(
    database: &Database,
    blob_store: &BlobStore,
    user: &User,
    file_id: &str,
    version_id: &str,
) -> AppResult<()> {
    let file = load_file(database, user, file_id, Access::Edit).await?;
    let version = load_version(database, &file, version_id).await?;

    if file.current_version_id.as_deref() == Some(version.id.as_str()) {
        return Err(AppError::Validation(
            "The current version cannot be deleted. Restore another version first.".to_string(),
        ));
    }

    versions::delete(&database.writer, &version.id).await?;
    remove_unreferenced_blobs(database, blob_store, &[version.blob_id]).await;
    Ok(())
}
