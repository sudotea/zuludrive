use serde::Serialize;

use crate::db::{Database, nodes, shares};
use crate::error::{AppError, AppResult};
use crate::models::node::Owner;
use crate::models::user::User;
use crate::services::files::trash;
use crate::storage::BlobStore;

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct StorageDetails {
    pub used_bytes: i64,
    pub limit_bytes: Option<i64>,
    pub current_bytes: i64,
    pub old_version_bytes: i64,
    pub trash_bytes: i64,
    pub categories: Vec<CategoryUsage>,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct CategoryUsage {
    pub category: String,
    pub file_count: i64,
    pub bytes: i64,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct MyLinkView {
    pub id: String,
    pub node_id: String,
    pub node_name: String,
    #[schema(value_type = crate::models::node::NodeKind)]
    pub node_kind: String,
    #[schema(value_type = crate::services::sharing::link_type::LinkType)]
    pub link_type: String,
    pub has_password: bool,
    pub expires_at: Option<i64>,
    pub download_limit: Option<i64>,
    pub download_count: i64,
    pub created_at: i64,
}

pub async fn storage(database: &Database, user: &User) -> AppResult<StorageDetails> {
    let used_bytes = nodes::storage_used(&database.reader, &Owner::User(user.id.clone())).await?;
    let breakdown = nodes::storage_breakdown(&database.reader, &user.id).await?;
    let categories = category_usage(nodes::storage_by_category(&database.reader, &user.id).await?);
    Ok(StorageDetails {
        used_bytes,
        limit_bytes: user.quota_bytes,
        current_bytes: breakdown.current_bytes,
        old_version_bytes: breakdown.old_version_bytes,
        trash_bytes: breakdown.trash_bytes,
        categories,
    })
}

pub fn category_usage(totals: Vec<nodes::CategoryTotal>) -> Vec<CategoryUsage> {
    totals
        .into_iter()
        .map(|total| CategoryUsage {
            category: total.category,
            file_count: total.file_count,
            bytes: total.bytes,
        })
        .collect()
}

pub async fn my_links(database: &Database, user: &User) -> AppResult<Vec<MyLinkView>> {
    let rows = shares::list_created_by(&database.reader, &user.id).await?;
    Ok(rows
        .into_iter()
        .map(|row| MyLinkView {
            id: row.id,
            node_id: row.node_id,
            node_name: row.node_name,
            node_kind: row.node_kind,
            link_type: row.link_type,
            has_password: row.has_password,
            expires_at: row.expires_at,
            download_limit: row.download_limit,
            download_count: row.download_count,
            created_at: row.created_at,
        })
        .collect())
}

pub async fn empty_trash(database: &Database, blob_store: &BlobStore, user: &User) -> AppResult<usize> {
    let trashed = nodes::list_trashed(&database.reader, &user.id).await?;
    let mut deleted_count = 0;
    for node in trashed.into_iter().filter(|node| node.owner_user_id.as_deref() == Some(user.id.as_str())) {
        match trash::delete_permanently(database, blob_store, user, &node.id).await {
            Ok(_) => deleted_count += 1,
            Err(AppError::NotFound) => {}
            Err(error) => return Err(error),
        }
    }
    Ok(deleted_count)
}
