use serde::Serialize;

use crate::clock::now_unix;
use crate::db::{Database, admin, groups};
use crate::error::{AppError, AppResult};
use crate::ids::is_valid_id;

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct AdminGroupView {
    pub id: String,
    pub name: String,
    pub quota_bytes: Option<i64>,
    pub member_count: i64,
    pub used_bytes: i64,
    pub created_by_name: Option<String>,
    pub created_at: i64,
}

pub async fn list(database: &Database) -> AppResult<Vec<AdminGroupView>> {
    let rows = admin::list_groups(&database.reader).await?;
    Ok(rows
        .into_iter()
        .map(|row| AdminGroupView {
            id: row.id,
            name: row.name,
            quota_bytes: row.quota_bytes,
            member_count: row.member_count,
            used_bytes: row.used_bytes,
            created_by_name: row.created_by_name,
            created_at: row.created_at,
        })
        .collect())
}

pub async fn set_quota(database: &Database, group_id: &str, quota_bytes: Option<i64>) -> AppResult<()> {
    if !is_valid_id(group_id) {
        return Err(AppError::NotFound);
    }
    if quota_bytes.is_some_and(|bytes| bytes < 0) {
        return Err(AppError::Validation("Quota cannot be negative".to_string()));
    }
    let updated = admin::set_group_quota(&database.writer, group_id, quota_bytes, now_unix()).await?;
    if updated == 0 {
        return Err(AppError::NotFound);
    }
    Ok(())
}

pub async fn delete(database: &Database, group_id: &str) -> AppResult<()> {
    if !is_valid_id(group_id) || !groups::exists(&database.reader, group_id).await? {
        return Err(AppError::NotFound);
    }
    if groups::owns_nodes(&database.reader, group_id).await? {
        return Err(AppError::Conflict(
            "This group still owns files. Its members need to move or delete them first.".to_string(),
        ));
    }
    groups::delete(&database.writer, group_id).await?;
    Ok(())
}
