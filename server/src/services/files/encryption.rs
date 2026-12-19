use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use serde::{Deserialize, Serialize};

use crate::clock::now_unix;
use crate::db::encrypted_folders::{self, NewFolderKey};
use crate::db::Database;
use crate::error::{AppError, AppResult};
use crate::models::node::{ENCRYPTED_NAME_SUFFIX, Node, Owner};
use crate::models::user::User;
use crate::services::files::access::{self, Access, FolderLocation, NodeRef};
use crate::services::files::folders;
use crate::services::files::naming::OnConflict;

const MIN_ITERATIONS: i64 = 100_000;
const MAX_ITERATIONS: i64 = 10_000_000;
const SALT_BYTES: usize = 16;
const WRAPPED_KEY_BYTES: usize = 40;

#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct FolderKeyParams {
    pub salt: String,
    pub iterations: i64,
    pub wrapped_key: String,
}

#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct CreateEncryptedFolder {
    pub parent_id: String,
    pub name: String,
    #[serde(flatten)]
    pub key: FolderKeyParams,
}

#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct ChangeFolderKey {
    pub previous_wrapped_key: String,
    #[serde(flatten)]
    pub key: FolderKeyParams,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct FolderKeyView {
    pub salt: String,
    pub iterations: i64,
    pub wrapped_key: String,
}

fn decoded_length(text: &str) -> Option<usize> {
    STANDARD.decode(text).ok().map(|bytes| bytes.len())
}

fn validate_key(key: &FolderKeyParams) -> AppResult<()> {
    let is_valid = decoded_length(&key.salt) == Some(SALT_BYTES)
        && decoded_length(&key.wrapped_key) == Some(WRAPPED_KEY_BYTES)
        && (MIN_ITERATIONS..=MAX_ITERATIONS).contains(&key.iterations);
    if is_valid {
        Ok(())
    } else {
        Err(AppError::Validation("The folder key is not valid".to_string()))
    }
}

fn encrypted_folder_error() -> AppError {
    AppError::Validation("Encrypted folders cannot be shared, moved or opened this way".to_string())
}

pub async fn encrypted_root(database: &Database, node_id: &str) -> AppResult<Option<String>> {
    Ok(encrypted_folders::encrypted_root(&database.reader, node_id).await?)
}

pub async fn location_root(database: &Database, location: &FolderLocation) -> AppResult<Option<String>> {
    match &location.parent_id {
        Some(parent_id) => encrypted_root(database, parent_id).await,
        None => Ok(None),
    }
}

pub async fn ensure_not_encrypted(database: &Database, node_id: &str) -> AppResult<()> {
    let inside = encrypted_root(database, node_id).await?.is_some();
    let contains = !encrypted_folders::encrypted_folders_inside(&database.reader, node_id).await?.is_empty();
    if inside || contains {
        return Err(encrypted_folder_error());
    }
    Ok(())
}

pub async fn ensure_no_encrypted_folder_inside(database: &Database, node_id: &str) -> AppResult<()> {
    if encrypted_folders::encrypted_folders_inside(&database.reader, node_id).await?.is_empty() {
        Ok(())
    } else {
        Err(encrypted_folder_error())
    }
}

pub async fn ensure_name_fits(database: &Database, location: &FolderLocation, name: &str) -> AppResult<()> {
    if location_root(database, location).await?.is_some() && !name.ends_with(ENCRYPTED_NAME_SUFFIX) {
        return Err(AppError::Validation(
            "Only files encrypted in the browser can be added to an encrypted folder".to_string(),
        ));
    }
    Ok(())
}

pub async fn ensure_same_side(database: &Database, node: &Node, target: &FolderLocation) -> AppResult<()> {
    let node_root = match &node.parent_id {
        Some(parent_id) => encrypted_root(database, parent_id).await?,
        None => None,
    };
    let target_root = location_root(database, target).await?;
    let node_contains_encrypted = !encrypted_folders::encrypted_folders_inside(&database.reader, &node.id).await?.is_empty();
    if node_root != target_root || (target_root.is_some() && node_contains_encrypted) {
        return Err(encrypted_folder_error());
    }
    Ok(())
}

pub async fn create(database: &Database, user: &User, request: CreateEncryptedFolder) -> AppResult<Node> {
    validate_key(&request.key)?;
    let parent = NodeRef::parse(&request.parent_id)?;
    let location = access::resolve_folder(database, user, &parent, Access::Edit).await?;
    if location.owner != Owner::User(user.id.clone()) {
        return Err(AppError::Validation("Encrypted folders can only be made in your own drive".to_string()));
    }
    if location_root(database, &location).await?.is_some() {
        return Err(AppError::Validation("An encrypted folder cannot be made inside another one".to_string()));
    }

    let (folder, _) = folders::create_folder(database, user, &parent, &request.name, OnConflict::Fail).await?;
    let key = NewFolderKey {
        node_id: &folder.id,
        salt: &request.key.salt,
        iterations: request.key.iterations,
        wrapped_key: &request.key.wrapped_key,
        now: now_unix(),
    };
    encrypted_folders::insert(&database.writer, &key).await?;
    access::reload_node(database, &folder.id).await
}

async fn load_own_encrypted_folder(database: &Database, user: &User, node_id: &str) -> AppResult<Node> {
    let node = access::load_node(database, user, node_id, Access::Edit).await?;
    if node.owner_user_id.as_deref() != Some(user.id.as_str()) || !node.is_encrypted_folder {
        return Err(AppError::NotFound);
    }
    Ok(node)
}

pub async fn key(database: &Database, user: &User, node_id: &str) -> AppResult<FolderKeyView> {
    let node = load_own_encrypted_folder(database, user, node_id).await?;
    let record = encrypted_folders::find(&database.reader, &node.id).await?.ok_or(AppError::NotFound)?;
    Ok(FolderKeyView {
        salt: record.salt,
        iterations: record.iterations,
        wrapped_key: record.wrapped_key,
    })
}

pub async fn change_key(database: &Database, user: &User, node_id: &str, request: ChangeFolderKey) -> AppResult<()> {
    validate_key(&request.key)?;
    let node = load_own_encrypted_folder(database, user, node_id).await?;
    let key = NewFolderKey {
        node_id: &node.id,
        salt: &request.key.salt,
        iterations: request.key.iterations,
        wrapped_key: &request.key.wrapped_key,
        now: now_unix(),
    };
    let changed = encrypted_folders::replace_key(&database.writer, &request.previous_wrapped_key, &key).await?;
    if changed == 0 {
        return Err(AppError::Conflict("The folder password was changed somewhere else. Unlock the folder again".to_string()));
    }
    Ok(())
}
