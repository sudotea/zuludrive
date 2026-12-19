use crate::db::{Database, groups, nodes, users};
use crate::error::{AppError, AppResult};
use crate::models::node::Owner;

pub async fn limit_for(database: &Database, owner: &Owner) -> AppResult<Option<i64>> {
    match owner {
        Owner::User(user_id) => Ok(users::find_by_id(&database.reader, user_id)
            .await?
            .and_then(|user| user.quota_bytes)),
        Owner::Group(group_id) => Ok(groups::quota_bytes(&database.reader, group_id).await?),
    }
}

pub async fn remaining_bytes(database: &Database, owner: &Owner) -> AppResult<Option<u64>> {
    let Some(limit) = limit_for(database, owner).await? else {
        return Ok(None);
    };

    let used = nodes::storage_used(&database.reader, owner).await?;
    Ok(Some(limit.saturating_sub(used).max(0) as u64))
}

pub async fn ensure_room(database: &Database, owner: &Owner, additional_bytes: u64) -> AppResult<()> {
    match remaining_bytes(database, owner).await? {
        Some(remaining) if additional_bytes > remaining => Err(AppError::QuotaExceeded),
        _ => Ok(()),
    }
}
