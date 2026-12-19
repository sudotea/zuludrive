use serde::Serialize;
use serde_json::Value;

use crate::clock::now_unix;
use crate::db::activity::{self, NewActivity};
use crate::error::AppResult;
use crate::events::LiveEvent;
use crate::models::node::Node;
use crate::models::user::{User, avatar_url};
use crate::services::files::access::{self, Access};
use crate::state::AppState;

const ACTIVITY_LIMIT: i64 = 50;

pub mod actions {
    pub const CREATED_FOLDER: &str = "created_folder";
    pub const UPLOADED: &str = "uploaded";
    pub const UPLOADED_NEW_VERSION: &str = "uploaded_new_version";
    pub const UPLOADED_BY_LINK: &str = "uploaded_by_link";
    pub const RENAMED: &str = "renamed";
    pub const MOVED: &str = "moved";
    pub const TRASHED: &str = "trashed";
    pub const RESTORED: &str = "restored";
    pub const COPIED: &str = "copied";
    pub const COMMENTED: &str = "commented";
    pub const VERSION_RESTORED: &str = "version_restored";
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct ActivityView {
    pub id: i64,
    pub node_id: String,
    pub node_name: String,
    #[schema(value_type = crate::models::node::NodeKind)]
    pub node_kind: String,
    pub actor_name: Option<String>,
    pub actor_avatar_url: Option<String>,
    pub action: String,
    pub details: Value,
    pub created_at: i64,
}

pub fn folder_changed(state: &AppState, folder_id: Option<&str>, owner_user_id: Option<&str>) {
    state.events.publish(LiveEvent::FolderChanged {
        folder_id: folder_id.map(str::to_string),
        owner_user_id: owner_user_id.map(str::to_string),
    });
}

pub async fn record(state: &AppState, node: &Node, actor_user_id: Option<&str>, action: &str, details: Value) {
    let serialized = details.to_string();
    let result = activity::insert(
        &state.database.writer,
        &NewActivity {
            node_id: &node.id,
            parent_id: node.parent_id.as_deref(),
            actor_user_id,
            action,
            details: &serialized,
            created_at: now_unix(),
        },
    )
    .await;
    if let Err(error) = result {
        tracing::warn!(%error, action, "failed to record activity");
    }
    folder_changed(state, node.parent_id.as_deref(), node.owner_user_id.as_deref());
}

pub async fn list(state: &AppState, user: &User, node_id: &str) -> AppResult<Vec<ActivityView>> {
    access::load_node(&state.database, user, node_id, Access::View).await?;
    let rows = activity::list_for_node(&state.database.reader, node_id, ACTIVITY_LIMIT).await?;
    Ok(rows
        .into_iter()
        .map(|row| ActivityView {
            actor_avatar_url: row
                .actor_user_id
                .as_deref()
                .and_then(|actor_id| avatar_url(actor_id, row.actor_avatar_blob_id.as_deref())),
            id: row.id,
            node_id: row.node_id,
            node_name: row.node_name,
            node_kind: row.node_kind,
            actor_name: row.actor_name,
            action: row.action,
            details: serde_json::from_str(&row.details).unwrap_or(Value::Null),
            created_at: row.created_at,
        })
        .collect())
}
