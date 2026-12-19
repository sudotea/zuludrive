use crate::clock::now_unix;
use crate::db::{Database, nodes};
use crate::error::{AppError, AppResult};
use crate::models::node::Node;
use crate::models::user::User;
use crate::services::files::{encryption, file_types};
use crate::services::files::locks;
use crate::services::files::access::{self, Access, FolderLocation, NodeRef};
use crate::services::files::naming::{NamePlan, OnConflict, map_unique_violation, plan_name, validate_name};

pub struct NodeChanges {
    pub name: Option<String>,
    pub parent: Option<NodeRef>,
    pub on_conflict: OnConflict,
}

pub async fn update_node(
    database: &Database,
    user: &User,
    node_id: &str,
    changes: NodeChanges,
    blocked_extensions: &[String],
) -> AppResult<Node> {
    let node = access::load_node(database, user, node_id, Access::Edit).await?;

    if changes.parent.is_some() {
        locks::ensure_unlocked(database, user, &node.id).await?;
    }

    let target = match &changes.parent {
        Some(parent) => access::resolve_folder(database, user, parent, Access::Edit).await?,
        None => FolderLocation::parent_of(&node),
    };

    if target.owner != node.owner() {
        return Err(AppError::Validation(
            "Moving items between different owners is not supported yet".to_string(),
        ));
    }

    if node.is_folder() && access::is_inside(database, &target, &node.id).await? {
        return Err(AppError::Validation(
            "A folder cannot be moved into itself".to_string(),
        ));
    }

    let requested_name = match &changes.name {
        Some(name) => validate_name(name)?,
        None => node.name.clone(),
    };
    if node.is_file() && requested_name != node.name {
        file_types::ensure_allowed(blocked_extensions, &requested_name)?;
    }

    if requested_name == node.name && target.parent_id == node.parent_id {
        return Ok(node);
    }
    if target.parent_id != node.parent_id {
        encryption::ensure_same_side(database, &node, &target).await?;
    }
    if requested_name != node.name {
        encryption::ensure_name_fits(database, &target, &requested_name).await?;
    }

    let plan = plan_name(
        database,
        &target,
        &requested_name,
        node.is_folder(),
        changes.on_conflict,
        Some(&node.id),
    )
    .await?;

    let (final_name, replaced_node) = match plan {
        NamePlan::Use(available_name) => (available_name, None),
        NamePlan::Skip(_) => return Ok(node),
        NamePlan::Replace(existing) => (requested_name, Some(existing)),
    };

    let now = now_unix();
    let mut transaction = database.writer.begin().await?;

    if let Some(replaced_node) = &replaced_node {
        nodes::set_trashed(&mut *transaction, &replaced_node.id, now, &user.id).await?;
    }

    nodes::update_location(
        &mut *transaction,
        &node.id,
        &final_name,
        target.parent_id.as_deref(),
        now,
    )
    .await
    .map_err(|error| map_unique_violation(error, &final_name))?;

    transaction.commit().await?;
    access::reload_node(database, &node.id).await
}
