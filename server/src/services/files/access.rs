use crate::db::{Database, groups, nodes};
use crate::error::{AppError, AppResult};
use crate::ids::is_valid_id;
use crate::models::node::{Node, Owner};
use crate::models::user::User;

const ROOT_REFERENCE: &str = "root";
const GROUP_ROOT_PREFIX: &str = "group:";
const ROLE_EDITOR: &str = "editor";
const ROLE_COMMENTER: &str = "commenter";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Access {
    View,
    Comment,
    Edit,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NodeRef {
    Root,
    GroupRoot(String),
    Node(String),
}

impl NodeRef {
    pub fn parse(value: &str) -> AppResult<Self> {
        if value == ROOT_REFERENCE {
            return Ok(Self::Root);
        }
        if let Some(group_id) = value.strip_prefix(GROUP_ROOT_PREFIX) {
            if is_valid_id(group_id) {
                return Ok(Self::GroupRoot(group_id.to_string()));
            }
        }
        if is_valid_id(value) {
            return Ok(Self::Node(value.to_string()));
        }
        Err(AppError::NotFound)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FolderLocation {
    pub owner: Owner,
    pub parent_id: Option<String>,
}

impl FolderLocation {
    pub fn user_root(user: &User) -> Self {
        Self {
            owner: Owner::User(user.id.clone()),
            parent_id: None,
        }
    }

    pub fn inside(folder: &Node) -> Self {
        Self {
            owner: folder.owner(),
            parent_id: Some(folder.id.clone()),
        }
    }

    pub fn parent_of(node: &Node) -> Self {
        Self {
            owner: node.owner(),
            parent_id: node.parent_id.clone(),
        }
    }
}

pub async fn reload_node(database: &Database, node_id: &str) -> AppResult<Node> {
    nodes::find_by_id(&database.writer, node_id)
        .await?
        .ok_or(AppError::NotFound)
}

pub async fn owns(database: &Database, user: &User, node: &Node) -> AppResult<bool> {
    match node.owner() {
        Owner::User(owner_id) => Ok(owner_id == user.id),
        Owner::Group(group_id) => Ok(groups::is_member(&database.reader, &group_id, &user.id).await?),
    }
}

pub async fn has_access(database: &Database, user: &User, node: &Node, access: Access) -> AppResult<bool> {
    if owns(database, user, node).await? {
        return Ok(true);
    }

    let roles = nodes::grant_roles(&database.reader, &node.id, &user.id).await?;
    Ok(match access {
        Access::View => !roles.is_empty(),
        Access::Comment => roles.iter().any(|role| role == ROLE_EDITOR || role == ROLE_COMMENTER),
        Access::Edit => roles.iter().any(|role| role == ROLE_EDITOR),
    })
}

pub async fn load_node(database: &Database, user: &User, node_id: &str, access: Access) -> AppResult<Node> {
    if !is_valid_id(node_id) {
        return Err(AppError::NotFound);
    }

    let chain = nodes::ancestor_chain(&database.reader, node_id).await?;
    let Some(node) = chain.last().cloned() else {
        return Err(AppError::NotFound);
    };

    if chain.iter().any(Node::is_trashed) || !has_access(database, user, &node, access).await? {
        return Err(AppError::NotFound);
    }

    Ok(node)
}

pub async fn load_node_in_any_state(
    database: &Database,
    user: &User,
    node_id: &str,
    access: Access,
) -> AppResult<Node> {
    if !is_valid_id(node_id) {
        return Err(AppError::NotFound);
    }

    let node = nodes::find_by_id(&database.reader, node_id)
        .await?
        .ok_or(AppError::NotFound)?;

    if !has_access(database, user, &node, access).await? {
        return Err(AppError::NotFound);
    }

    Ok(node)
}

pub async fn load_folder(database: &Database, user: &User, node_id: &str, access: Access) -> AppResult<Node> {
    let node = load_node(database, user, node_id, access).await?;
    if !node.is_folder() {
        return Err(AppError::Validation("This item is not a folder".to_string()));
    }
    Ok(node)
}

pub async fn resolve_folder(
    database: &Database,
    user: &User,
    folder: &NodeRef,
    access: Access,
) -> AppResult<FolderLocation> {
    match folder {
        NodeRef::Root => Ok(FolderLocation::user_root(user)),
        NodeRef::GroupRoot(group_id) => {
            if !groups::is_member(&database.reader, group_id, &user.id).await? {
                return Err(AppError::NotFound);
            }
            Ok(FolderLocation {
                owner: Owner::Group(group_id.clone()),
                parent_id: None,
            })
        }
        NodeRef::Node(folder_id) => {
            let folder = load_folder(database, user, folder_id, access).await?;
            Ok(FolderLocation::inside(&folder))
        }
    }
}

pub async fn is_inside(database: &Database, location: &FolderLocation, node_id: &str) -> AppResult<bool> {
    let Some(parent_id) = &location.parent_id else {
        return Ok(false);
    };

    let chain = nodes::ancestor_chain(&database.reader, parent_id).await?;
    Ok(chain.iter().any(|ancestor| ancestor.id == node_id))
}
