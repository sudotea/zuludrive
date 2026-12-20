use crate::clock::now_unix;
use crate::db::groups::{self, ROLE_MANAGER};
use crate::db::{Database, nodes, versions};
use crate::error::{AppError, AppResult};
use crate::models::node::{Node, Owner};
use crate::models::user::User;
use crate::services::files::access::{self, Access, FolderLocation};
use crate::services::files::naming::{NamePlan, OnConflict, map_unique_violation, plan_name};
use crate::storage::BlobStore;

pub async fn move_to_trash(database: &Database, user: &User, node_id: &str) -> AppResult<Node> {
    let node = access::load_node(database, user, node_id, Access::Edit).await?;
    nodes::set_trashed(&database.writer, &node.id, now_unix(), &user.id).await?;
    access::reload_node(database, &node.id).await
}

pub async fn restore(database: &Database, user: &User, node_id: &str) -> AppResult<Node> {
    let node = access::load_node_in_any_state(database, user, node_id, Access::Edit).await?;
    if !node.is_trashed() {
        return Err(AppError::Validation("This item is not in the trash".to_string()));
    }

    let location = restore_location(database, &node).await?;
    let plan = plan_name(
        database,
        &location,
        &node.name,
        node.is_folder(),
        OnConflict::KeepBoth,
        None,
    )
    .await?;

    let final_name = match plan {
        NamePlan::Use(available_name) => available_name,
        NamePlan::Replace(_) | NamePlan::Skip(_) => node.name.clone(),
    };

    nodes::restore(
        &database.writer,
        &node.id,
        &final_name,
        location.parent_id.as_deref(),
        now_unix(),
    )
    .await
    .map_err(|error| map_unique_violation(error, &final_name))?;

    access::reload_node(database, &node.id).await
}

async fn restore_location(database: &Database, node: &Node) -> AppResult<FolderLocation> {
    let Some(parent_id) = &node.parent_id else {
        return Ok(FolderLocation::parent_of(node));
    };

    let parent_chain = nodes::ancestor_chain(&database.reader, parent_id).await?;
    let parent_is_live = !parent_chain.is_empty() && !parent_chain.iter().any(Node::is_trashed);

    if parent_is_live {
        Ok(FolderLocation::parent_of(node))
    } else {
        Ok(FolderLocation {
            owner: node.owner(),
            parent_id: None,
        })
    }
}

pub async fn delete_permanently(
    database: &Database,
    blob_store: &BlobStore,
    user: &User,
    node_id: &str,
) -> AppResult<Node> {
    let node = access::load_node_in_any_state(database, user, node_id, Access::Edit).await?;
    ensure_may_erase(database, user, &node).await?;
    erase_subtree(database, blob_store, &node.id).await?;
    Ok(node)
}

async fn ensure_may_erase(database: &Database, user: &User, node: &Node) -> AppResult<()> {
    let Owner::Group(group_id) = node.owner() else {
        return Ok(());
    };
    let role = groups::member_role(&database.reader, &group_id, &user.id).await?;
    if role.as_deref() == Some(ROLE_MANAGER) {
        Ok(())
    } else {
        Err(AppError::Forbidden("Only group managers can delete group files forever".to_string()))
    }
}

pub async fn erase_subtree(database: &Database, blob_store: &BlobStore, node_id: &str) -> AppResult<()> {
    let mut transaction = database.writer.begin().await?;
    let blob_ids = versions::blob_ids_in_subtree(&mut *transaction, node_id).await?;
    nodes::delete_subtree(&mut *transaction, node_id).await?;
    transaction.commit().await?;

    remove_unreferenced_blobs(database, blob_store, &blob_ids).await;
    Ok(())
}

pub async fn remove_unreferenced_blobs(database: &Database, blob_store: &BlobStore, blob_ids: &[String]) {
    for blob_id in blob_ids {
        match versions::blob_is_referenced(&database.writer, blob_id).await {
            Ok(true) => {}
            Ok(false) => {
                if let Err(error) = blob_store.delete(blob_id).await {
                    tracing::warn!(%blob_id, error = ?error, "failed to delete blob");
                }
            }
            Err(error) => tracing::warn!(%blob_id, %error, "failed to check blob references"),
        }
    }
}
