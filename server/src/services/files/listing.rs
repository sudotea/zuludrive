use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use serde::{Deserialize, Serialize};

use crate::db::groups;
use crate::db::nodes::{self, ChildPosition};
use crate::db::Database;
use crate::error::{AppError, AppResult};
use crate::models::node::{Breadcrumb, Node, NodeView, Owner};
use crate::models::user::User;
use crate::services::files::locks;
use crate::services::files::access::{self, Access, NodeRef};
use crate::services::files::collections;
use crate::services::files::encryption;

const DEFAULT_PAGE_SIZE: i64 = 200;
const MAX_PAGE_SIZE: i64 = 1000;

#[derive(Serialize, utoipa::ToSchema)]
pub struct GroupSpace {
    pub id: String,
    pub name: String,
    pub icon: String,
    pub color: String,
    pub used_bytes: i64,
    pub quota_bytes: Option<i64>,
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct NodeDetails {
    pub node: Option<NodeView>,
    pub path: Vec<Breadcrumb>,
    pub can_edit: bool,
    pub group: Option<GroupSpace>,
    pub encrypted_root_id: Option<String>,
}

async fn group_space(database: &Database, user: &User, group_id: &str) -> AppResult<Option<GroupSpace>> {
    let Some(summary) = groups::list_for_user(&database.reader, &user.id)
        .await?
        .into_iter()
        .find(|group| group.id == group_id)
    else {
        return Ok(None);
    };
    let owner = Owner::Group(group_id.to_string());
    Ok(Some(GroupSpace {
        used_bytes: nodes::storage_used(&database.reader, &owner).await?,
        quota_bytes: groups::quota_bytes(&database.reader, group_id).await?,
        id: summary.id,
        name: summary.name,
        icon: summary.icon,
        color: summary.color,
    }))
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct ChildrenPage {
    pub items: Vec<NodeView>,
    pub next_cursor: Option<String>,
}

#[derive(Serialize, Deserialize)]
struct CursorData {
    kind: String,
    name: String,
    id: String,
}

pub async fn node_details(database: &Database, user: &User, node_ref: &NodeRef) -> AppResult<NodeDetails> {
    let node_id = match node_ref {
        NodeRef::Root => {
            return Ok(NodeDetails {
                node: None,
                path: Vec::new(),
                can_edit: true,
                group: None,
                encrypted_root_id: None,
            });
        }
        NodeRef::GroupRoot(group_id) => {
            let group = group_space(database, user, group_id).await?.ok_or(AppError::NotFound)?;
            return Ok(NodeDetails {
                node: None,
                path: Vec::new(),
                can_edit: true,
                group: Some(group),
                encrypted_root_id: None,
            });
        }
        NodeRef::Node(node_id) => node_id,
    };

    let node = access::load_node(database, user, node_id, Access::View).await?;
    let path = if access::owns(database, user, &node).await? {
        let chain = nodes::ancestor_chain(&database.reader, &node.id).await?;
        chain
            .iter()
            .filter(|ancestor| ancestor.id != node.id)
            .map(Breadcrumb::from)
            .collect()
    } else {
        Vec::new()
    };
    let can_edit = access::has_access(database, user, &node, Access::Edit).await?;
    let group = match &node.owner_group_id {
        Some(group_id) => group_space(database, user, group_id).await?,
        None => None,
    };

    let encrypted_root_id = encryption::encrypted_root(database, &node.id).await?;
    Ok(NodeDetails {
        node: Some(NodeView::from(&node)),
        path,
        can_edit,
        group,
        encrypted_root_id,
    })
}

pub async fn list_children(
    database: &Database,
    user: &User,
    folder: &NodeRef,
    cursor: Option<&str>,
    limit: Option<i64>,
) -> AppResult<ChildrenPage> {
    let location = access::resolve_folder(database, user, folder, Access::View).await?;
    if let Some(folder_id) = location.parent_id.as_deref() {
        locks::ensure_unlocked(database, user, folder_id).await?;
    }
    let page_size = limit.unwrap_or(DEFAULT_PAGE_SIZE).clamp(1, MAX_PAGE_SIZE);
    let after = cursor.map(decode_cursor).transpose()?;

    let mut rows = nodes::list_children(
        &database.reader,
        &location.owner,
        location.parent_id.as_deref(),
        after.as_ref(),
        page_size + 1,
    )
    .await?;

    let has_more = rows.len() as i64 > page_size;
    rows.truncate(page_size as usize);
    let next_cursor = if has_more { rows.last().map(encode_cursor) } else { None };

    Ok(ChildrenPage {
        items: collections::to_views(database, user, &rows).await?,
        next_cursor,
    })
}

pub async fn list_trash(database: &Database, user: &User) -> AppResult<Vec<NodeView>> {
    let trashed = nodes::list_trashed(&database.reader, &user.id).await?;
    Ok(trashed.iter().map(NodeView::from).collect())
}

fn encode_cursor(node: &Node) -> String {
    let data = CursorData {
        kind: node.kind.clone(),
        name: node.name.clone(),
        id: node.id.clone(),
    };
    URL_SAFE_NO_PAD.encode(serde_json::to_vec(&data).unwrap_or_default())
}

fn decode_cursor(cursor: &str) -> AppResult<ChildPosition> {
    let invalid_cursor = || AppError::Validation("Invalid cursor".to_string());
    let bytes = URL_SAFE_NO_PAD.decode(cursor).map_err(|_| invalid_cursor())?;
    let data: CursorData = serde_json::from_slice(&bytes).map_err(|_| invalid_cursor())?;

    Ok(ChildPosition {
        kind: data.kind,
        name: data.name,
        id: data.id,
    })
}
