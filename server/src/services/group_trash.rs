use serde::{Deserialize, Serialize};

use crate::clock::now_unix;
use crate::db::{Database, groups, nodes};
use crate::error::{AppError, AppResult};
use crate::models::node::NodeView;
use crate::models::user::User;
use crate::services::files::trash;
use crate::services::groups::{GroupView, find_group_view, require_role};
use crate::services::profile::preferences::TRASH_RETENTION_CHOICES;
use crate::storage::BlobStore;

#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct GroupTrashSettings {
    pub retention_days: Option<i64>,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct EmptiedGroupTrash {
    pub deleted: usize,
}

pub async fn list(database: &Database, user: &User, group_id: &str) -> AppResult<Vec<NodeView>> {
    require_role(database, user, group_id, false).await?;
    let trashed = nodes::list_group_trashed(&database.reader, group_id).await?;
    Ok(trashed.iter().map(NodeView::from).collect())
}

pub async fn empty(
    database: &Database,
    blob_store: &BlobStore,
    user: &User,
    group_id: &str,
) -> AppResult<EmptiedGroupTrash> {
    require_role(database, user, group_id, true).await?;
    let trashed = nodes::list_group_trashed(&database.reader, group_id).await?;
    for node in &trashed {
        trash::erase_subtree(database, blob_store, &node.id).await?;
    }
    Ok(EmptiedGroupTrash { deleted: trashed.len() })
}

pub async fn save_settings(
    database: &Database,
    user: &User,
    group_id: &str,
    settings: GroupTrashSettings,
) -> AppResult<GroupView> {
    require_role(database, user, group_id, true).await?;
    if settings.retention_days.is_some_and(|days| !TRASH_RETENTION_CHOICES.contains(&days)) {
        return Err(AppError::Validation("Choose how often the trash empties from the list".to_string()));
    }
    groups::set_trash_retention(&database.writer, group_id, settings.retention_days, now_unix()).await?;
    find_group_view(database, user, group_id).await
}
