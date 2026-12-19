use std::collections::{HashMap, HashSet};

use anyhow::anyhow;

use crate::clock::now_unix;
use crate::db::nodes::{self, NewNode};
use crate::db::versions::{self, NewVersion};
use crate::db::Database;
use crate::error::{AppError, AppResult};
use crate::ids::new_id;
use crate::models::node::Node;
use crate::models::user::User;
use crate::services::files::{encryption, file_types};
use crate::services::files::locks;
use crate::services::files::access::{self, Access, FolderLocation, NodeRef};
use crate::services::files::naming::{
    NamePlan, OnConflict, WriteOutcome, map_unique_violation, plan_name, validate_name,
};
use crate::services::files::quota;

pub struct CopyRequest {
    pub target: NodeRef,
    pub name: Option<String>,
    pub on_conflict: OnConflict,
}

pub async fn copy_node(
    database: &Database,
    user: &User,
    node_id: &str,
    request: CopyRequest,
    blocked_extensions: &[String],
) -> AppResult<(Node, WriteOutcome)> {
    let source = access::load_node(database, user, node_id, Access::View).await?;
    if locks::has_locked_content(database, user, &source.id).await? {
        return Err(AppError::Locked);
    }
    let location = access::resolve_folder(database, user, &request.target, Access::Edit).await?;

    if source.is_folder() && access::is_inside(database, &location, &source.id).await? {
        return Err(AppError::Validation(
            "A folder cannot be copied into itself".to_string(),
        ));
    }

    let requested_name = match &request.name {
        Some(name) => validate_name(name)?,
        None => source.name.clone(),
    };
    if source.is_file() && requested_name != source.name {
        file_types::ensure_allowed(blocked_extensions, &requested_name)?;
    }
    encryption::ensure_no_encrypted_folder_inside(database, &source.id).await?;
    encryption::ensure_same_side(database, &source, &location).await?;
    encryption::ensure_name_fits(database, &location, &requested_name).await?;

    let plan = plan_name(
        database,
        &location,
        &requested_name,
        source.is_folder(),
        request.on_conflict,
        None,
    )
    .await?;

    let (final_name, replaced_node) = match plan {
        NamePlan::Use(available_name) => (available_name, None),
        NamePlan::Skip(existing) => return Ok((existing, WriteOutcome::Skipped)),
        NamePlan::Replace(existing) => (requested_name, Some(existing)),
    };

    let items = live_subtree(database, &source).await?;
    let total_bytes: u64 = items
        .iter()
        .filter(|item| item.is_file())
        .map(|item| item.size_bytes.max(0) as u64)
        .sum();
    quota::ensure_room(database, &location.owner, total_bytes).await?;

    let copy_id = write_copies(database, user, &source, &items, &location, &final_name, replaced_node.as_ref()).await?;
    let copy = access::reload_node(database, &copy_id).await?;
    let outcome = if replaced_node.is_some() {
        WriteOutcome::Replaced
    } else {
        WriteOutcome::Created
    };

    Ok((copy, outcome))
}

async fn live_subtree(database: &Database, source: &Node) -> AppResult<Vec<Node>> {
    let all_nodes = nodes::subtree(&database.reader, &source.id).await?;
    let mut included_ids: HashSet<String> = HashSet::new();
    let mut live_nodes = Vec::new();

    for node in all_nodes {
        let is_source = node.id == source.id;
        let parent_included = node
            .parent_id
            .as_ref()
            .is_some_and(|parent_id| included_ids.contains(parent_id));

        if node.is_trashed() || !(is_source || parent_included) {
            continue;
        }

        included_ids.insert(node.id.clone());
        live_nodes.push(node);
    }

    Ok(live_nodes)
}

async fn write_copies(
    database: &Database,
    user: &User,
    source: &Node,
    items: &[Node],
    location: &FolderLocation,
    final_name: &str,
    replaced_node: Option<&Node>,
) -> AppResult<String> {
    let now = now_unix();
    let mut copied_ids: HashMap<String, String> = HashMap::new();
    let mut transaction = database.writer.begin().await?;

    if let Some(replaced_node) = replaced_node {
        nodes::set_trashed(&mut *transaction, &replaced_node.id, now, &user.id).await?;
    }

    for item in items {
        let is_source = item.id == source.id;
        let copy_id = new_id();
        let copy_version_id = item.current_version_id.as_ref().map(|_| new_id());
        let parent_id = if is_source {
            location.parent_id.clone()
        } else {
            item.parent_id
                .as_ref()
                .and_then(|parent_id| copied_ids.get(parent_id))
                .cloned()
        };
        let name = if is_source { final_name } else { item.name.as_str() };

        let new_node = NewNode {
            id: &copy_id,
            owner: &location.owner,
            parent_id: parent_id.as_deref(),
            name,
            kind: &item.kind,
            category: &item.category,
            current_version_id: copy_version_id.as_deref(),
            size_bytes: item.size_bytes,
            mime: item.mime.as_deref(),
            created_by: &user.id,
            created_at: now,
        };
        nodes::insert(&mut *transaction, &new_node)
            .await
            .map_err(|error| map_unique_violation(error, name))?;

        if let (Some(copy_version_id), Some(source_version_id)) = (&copy_version_id, &item.current_version_id) {
            let source_version = versions::find_for_node(&mut *transaction, &item.id, source_version_id)
                .await?
                .ok_or_else(|| anyhow!("file {} is missing its current version", item.id))?;

            let new_version = NewVersion {
                id: copy_version_id,
                node_id: &copy_id,
                blob_id: &source_version.blob_id,
                size_bytes: source_version.size_bytes,
                sha256: &source_version.sha256,
                mime: source_version.mime.as_deref(),
                created_by: &user.id,
                created_at: now,
            };
            versions::insert(&mut *transaction, &new_version).await?;
        }

        copied_ids.insert(item.id.clone(), copy_id);
    }

    transaction.commit().await?;

    copied_ids
        .remove(&source.id)
        .ok_or_else(|| AppError::Internal(anyhow!("copy of {} was not created", source.id)))
}
