use serde::{Deserialize, Serialize};

use crate::clock::now_unix;
use crate::db::grants::{self, GrantRow, NewGrant};
use crate::db::{Database, groups, users};
use crate::error::{AppError, AppResult};
use crate::ids::{is_valid_id, new_id};
use crate::models::node::{Node, Owner};
use crate::models::user::User;
use crate::services::accounts::normalize_email;
use crate::services::files::access::{self, Access};
use crate::services::files::encryption;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum GrantRole {
    Viewer,
    Commenter,
    Editor,
}

impl GrantRole {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Viewer => "viewer",
            Self::Commenter => "commenter",
            Self::Editor => "editor",
        }
    }
}

#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct AddGrantRequest {
    #[serde(default)]
    pub email: Option<String>,
    #[serde(default)]
    pub group_id: Option<String>,
    pub role: GrantRole,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Principal {
    User { id: String, name: String, email: String, avatar_url: Option<String> },
    Group { id: String, name: String },
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct GrantView {
    pub id: String,
    #[schema(value_type = GrantRole)]
    pub role: String,
    pub principal: Principal,
    pub created_at: i64,
}

impl From<GrantRow> for GrantView {
    fn from(row: GrantRow) -> Self {
        let principal = match (row.user_id, row.group_id) {
            (Some(user_id), _) => Principal::User {
                avatar_url: crate::models::user::avatar_url(&user_id, row.user_avatar_blob_id.as_deref()),
                id: user_id,
                name: row.user_name.unwrap_or_default(),
                email: row.user_email.unwrap_or_default(),
            },
            (None, group_id) => Principal::Group {
                id: group_id.unwrap_or_default(),
                name: row.group_name.unwrap_or_default(),
            },
        };

        Self {
            id: row.id,
            role: row.role,
            principal,
            created_at: row.created_at,
        }
    }
}

pub struct GrantChange {
    pub node_id: String,
    pub grant: GrantView,
}

async fn load_shareable(database: &Database, user: &User, node_id: &str) -> AppResult<Node> {
    access::load_node(database, user, node_id, Access::Edit).await
}

pub async fn owner(database: &Database, user: &User, node_id: &str) -> AppResult<Principal> {
    let node = access::load_node(database, user, node_id, Access::View).await?;
    match node.owner() {
        Owner::User(owner_id) => {
            let owner = users::find_by_id(&database.reader, &owner_id).await?.ok_or(AppError::NotFound)?;
            Ok(Principal::User {
                avatar_url: crate::models::user::avatar_url(&owner.id, owner.avatar_blob_id.as_deref()),
                id: owner.id,
                name: owner.display_name,
                email: owner.email,
            })
        }
        Owner::Group(group_id) => {
            let name = groups::name_of(&database.reader, &group_id).await?.ok_or(AppError::NotFound)?;
            Ok(Principal::Group { id: group_id, name })
        }
    }
}

pub async fn list(database: &Database, user: &User, node_id: &str) -> AppResult<Vec<GrantView>> {
    let node = load_shareable(database, user, node_id).await?;
    let rows = grants::list_for_node(&database.reader, &node.id).await?;
    Ok(rows.into_iter().map(GrantView::from).collect())
}

pub async fn add(database: &Database, user: &User, node_id: &str, request: AddGrantRequest) -> AppResult<GrantChange> {
    let node = load_shareable(database, user, node_id).await?;
    encryption::ensure_not_encrypted(database, &node.id).await?;

    let (grantee_user_id, grantee_group_id) = match (request.email.as_deref(), request.group_id.as_deref()) {
        (Some(email), None) => (Some(find_user_id(database, &node, email).await?), None),
        (None, Some(group_id)) => (None, Some(find_group_id(database, user, group_id).await?)),
        _ => {
            return Err(AppError::Validation(
                "Share with either an email address or a group".to_string(),
            ));
        }
    };

    let grant_id = new_id();
    let new_grant = NewGrant {
        id: &grant_id,
        node_id: &node.id,
        user_id: grantee_user_id.as_deref(),
        group_id: grantee_group_id.as_deref(),
        role: request.role.as_str(),
        created_by: &user.id,
        created_at: now_unix(),
    };
    grants::upsert(&database.writer, &new_grant).await?;

    let rows = grants::list_for_node(&database.writer, &node.id).await?;
    let saved = rows
        .into_iter()
        .find(|row| row.user_id == grantee_user_id && row.group_id == grantee_group_id)
        .ok_or_else(|| AppError::Internal(anyhow::anyhow!("grant was not saved")))?;

    Ok(GrantChange {
        node_id: node.id,
        grant: GrantView::from(saved),
    })
}

async fn find_user_id(database: &Database, node: &Node, email: &str) -> AppResult<String> {
    let grantee = users::find_by_email(&database.reader, &normalize_email(email))
        .await?
        .filter(|grantee| !grantee.is_disabled())
        .ok_or_else(|| AppError::Validation("No user with that email address".to_string()))?;

    if node.owner() == Owner::User(grantee.id.clone()) {
        return Err(AppError::Validation("This person already owns the item".to_string()));
    }

    Ok(grantee.id)
}

async fn find_group_id(database: &Database, user: &User, group_id: &str) -> AppResult<String> {
    if !is_valid_id(group_id) || !groups::is_member(&database.reader, group_id, &user.id).await? {
        return Err(AppError::Validation("You can only share with groups you belong to".to_string()));
    }
    Ok(group_id.to_string())
}

async fn load_grant(database: &Database, user: &User, grant_id: &str) -> AppResult<GrantRow> {
    if !is_valid_id(grant_id) {
        return Err(AppError::NotFound);
    }
    let grant = grants::find(&database.reader, grant_id)
        .await?
        .ok_or(AppError::NotFound)?;
    load_shareable(database, user, &grant.node_id).await?;
    Ok(grant)
}

pub async fn change_role(database: &Database, user: &User, grant_id: &str, role: GrantRole) -> AppResult<GrantChange> {
    let grant = load_grant(database, user, grant_id).await?;
    grants::update_role(&database.writer, &grant.id, role.as_str()).await?;

    let updated = grants::find(&database.writer, &grant.id)
        .await?
        .ok_or(AppError::NotFound)?;
    Ok(GrantChange {
        node_id: updated.node_id.clone(),
        grant: GrantView::from(updated),
    })
}

pub async fn remove(database: &Database, user: &User, grant_id: &str) -> AppResult<String> {
    let grant = load_grant(database, user, grant_id).await?;
    grants::delete(&database.writer, &grant.id).await?;
    Ok(grant.node_id)
}
