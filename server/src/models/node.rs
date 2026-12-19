use serde::Serialize;

use crate::db::Flag;

pub const KIND_FILE: &str = "file";
pub const KIND_FOLDER: &str = "folder";
pub const ENCRYPTED_NAME_SUFFIX: &str = ".zde";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Owner {
    User(String),
    Group(String),
}

impl Owner {
    pub fn id(&self) -> &str {
        match self {
            Self::User(user_id) => user_id,
            Self::Group(group_id) => group_id,
        }
    }

    pub fn user_id(&self) -> Option<&str> {
        match self {
            Self::User(user_id) => Some(user_id),
            Self::Group(_) => None,
        }
    }

    pub fn group_id(&self) -> Option<&str> {
        match self {
            Self::User(_) => None,
            Self::Group(group_id) => Some(group_id),
        }
    }
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct Node {
    pub id: String,
    pub owner_user_id: Option<String>,
    pub owner_group_id: Option<String>,
    pub parent_id: Option<String>,
    pub name: String,
    pub kind: String,
    pub category: String,
    pub current_version_id: Option<String>,
    pub size_bytes: i64,
    pub mime: Option<String>,
    pub created_at: i64,
    pub updated_at: i64,
    pub trashed_at: Option<i64>,
    pub color: Option<String>,
    #[sqlx(try_from = "Flag")]
    pub is_locked: bool,
    #[sqlx(try_from = "Flag")]
    pub is_encrypted_folder: bool,
    pub owner_name: Option<String>,
    pub owner_avatar_blob_id: Option<String>,
    pub modified_by_name: Option<String>,
}

impl Node {
    pub fn is_folder(&self) -> bool {
        self.kind == KIND_FOLDER
    }

    pub fn is_file(&self) -> bool {
        self.kind == KIND_FILE
    }

    pub fn is_trashed(&self) -> bool {
        self.trashed_at.is_some()
    }

    pub fn owner(&self) -> Owner {
        match (&self.owner_user_id, &self.owner_group_id) {
            (Some(user_id), _) => Owner::User(user_id.clone()),
            (None, Some(group_id)) => Owner::Group(group_id.clone()),
            (None, None) => Owner::User(String::new()),
        }
    }
}

#[allow(dead_code)]
#[derive(utoipa::ToSchema)]
#[schema(rename_all = "snake_case")]
pub enum NodeKind {
    File,
    Folder,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct NodeView {
    pub id: String,
    pub parent_id: Option<String>,
    pub name: String,
    #[schema(value_type = NodeKind)]
    pub kind: String,
    pub category: String,
    pub size_bytes: i64,
    pub mime: Option<String>,
    pub created_at: i64,
    pub updated_at: i64,
    pub trashed_at: Option<i64>,
    pub is_starred: bool,
    pub color: Option<String>,
    pub tags: Vec<TagView>,
    pub version_id: Option<String>,
    pub preview_url: Option<String>,
    pub comment_count: i64,
    pub is_locked: bool,
    pub is_encrypted_folder: bool,
    pub owner_user_id: Option<String>,
    pub owner_name: Option<String>,
    pub owner_avatar_url: Option<String>,
    pub modified_by_name: Option<String>,
}

#[derive(Debug, Clone, Serialize, sqlx::FromRow, utoipa::ToSchema)]
pub struct TagView {
    pub id: String,
    pub name: String,
    pub color: String,
}

impl NodeView {
    pub fn starred(mut self, is_starred: bool) -> Self {
        self.is_starred = is_starred;
        self
    }

    pub fn tagged(mut self, tags: Vec<TagView>) -> Self {
        self.tags = tags;
        self
    }

    pub fn with_comment_count(mut self, comment_count: i64) -> Self {
        self.comment_count = comment_count;
        self
    }

    pub fn with_preview_url(mut self, preview_url: Option<String>) -> Self {
        self.preview_url = preview_url;
        self
    }
}

impl From<&Node> for NodeView {
    fn from(node: &Node) -> Self {
        Self {
            id: node.id.clone(),
            parent_id: node.parent_id.clone(),
            name: node.name.clone(),
            kind: node.kind.clone(),
            category: node.category.clone(),
            size_bytes: node.size_bytes,
            mime: node.mime.clone(),
            created_at: node.created_at,
            updated_at: node.updated_at,
            trashed_at: node.trashed_at,
            is_starred: false,
            color: node.color.clone(),
            tags: Vec::new(),
            version_id: node.current_version_id.clone(),
            preview_url: None,
            comment_count: 0,
            is_locked: node.is_locked,
            is_encrypted_folder: node.is_encrypted_folder,
            owner_user_id: node.owner_user_id.clone(),
            owner_name: node.owner_name.clone(),
            owner_avatar_url: node
                .owner_user_id
                .as_deref()
                .and_then(|user_id| crate::models::user::avatar_url(user_id, node.owner_avatar_blob_id.as_deref())),
            modified_by_name: node.modified_by_name.clone(),
        }
    }
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct Breadcrumb {
    pub id: String,
    pub name: String,
}

impl From<&Node> for Breadcrumb {
    fn from(node: &Node) -> Self {
        Self {
            id: node.id.clone(),
            name: node.name.clone(),
        }
    }
}
