use crate::clock::now_unix;
use crate::db::Database;
use crate::db::nodes::{self, NewNode};
use crate::error::AppResult;
use crate::ids::new_id;
use crate::models::category;
use crate::models::node::{KIND_FOLDER, Node};
use crate::models::user::User;
use crate::services::files::access::{self, Access, NodeRef};
use crate::services::files::encryption;
use crate::services::files::naming::{
    NamePlan, OnConflict, WriteOutcome, map_unique_violation, name_taken_error, plan_name, validate_name,
};

pub async fn create_folder(
    database: &Database,
    user: &User,
    parent: &NodeRef,
    requested_name: &str,
    on_conflict: OnConflict,
) -> AppResult<(Node, WriteOutcome)> {
    let name = validate_name(requested_name)?;
    let location = access::resolve_folder(database, user, parent, Access::Edit).await?;
    encryption::ensure_name_fits(database, &location, &name).await?;

    let final_name = match plan_name(database, &location, &name, true, on_conflict, None).await? {
        NamePlan::Use(available_name) => available_name,
        NamePlan::Skip(existing) => return Ok((existing, WriteOutcome::Skipped)),
        NamePlan::Replace(_) => return Err(name_taken_error(&name)),
    };

    let folder_id = new_id();
    let new_folder = NewNode {
        id: &folder_id,
        owner: &location.owner,
        parent_id: location.parent_id.as_deref(),
        name: &final_name,
        kind: KIND_FOLDER,
        category: category::FOLDER,
        current_version_id: None,
        size_bytes: 0,
        mime: None,
        created_by: &user.id,
        created_at: now_unix(),
    };

    nodes::insert(&database.writer, &new_folder)
        .await
        .map_err(|error| map_unique_violation(error, &final_name))?;

    let folder = access::reload_node(database, &folder_id).await?;
    Ok((folder, WriteOutcome::Created))
}
