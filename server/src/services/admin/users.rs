use serde::{Deserialize, Deserializer, Serialize};

use crate::clock::now_unix;
use crate::db::admin::{self, AdminUserRow, UserFields};
use crate::db::nodes::{self, NewNode};
use crate::db::{Database, sessions, users};
use crate::services::admin::temporary_password;
use crate::error::{AppError, AppResult};
use crate::ids::{is_valid_id, new_id};
use crate::models::category;
use crate::models::node::{KIND_FOLDER, Owner};
use crate::models::user::avatar_url;
use crate::models::settings::ServerSettings;
use crate::models::user::User;
use crate::services::accounts::{self, NewAccount, normalize_email};
use crate::services::files::access::FolderLocation;
use crate::services::files::collections::escape_like;
use crate::services::files::naming::{NamePlan, OnConflict, plan_name};
use crate::services::files::trash::remove_unreferenced_blobs;
use crate::storage::BlobStore;

const MAX_DISPLAY_NAME_CHARACTERS: usize = 100;

fn present<'de, T, D>(deserializer: D) -> Result<Option<T>, D::Error>
where
    T: Deserialize<'de>,
    D: Deserializer<'de>,
{
    T::deserialize(deserializer).map(Some)
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct AdminUserView {
    pub id: String,
    pub email: String,
    pub display_name: String,
    pub is_admin: bool,
    pub quota_bytes: Option<i64>,
    pub is_disabled: bool,
    pub last_login_at: Option<i64>,
    pub created_at: i64,
    pub used_bytes: i64,
    pub two_factor_enabled: bool,
    pub avatar_url: Option<String>,
}

impl From<AdminUserRow> for AdminUserView {
    fn from(row: AdminUserRow) -> Self {
        Self {
            avatar_url: avatar_url(&row.id, row.avatar_blob_id.as_deref()),
            id: row.id,
            email: row.email,
            display_name: row.display_name,
            is_admin: row.is_admin,
            quota_bytes: row.quota_bytes,
            is_disabled: row.disabled_at.is_some(),
            last_login_at: row.last_login_at,
            two_factor_enabled: row.two_factor_enabled_at.is_some(),
            created_at: row.created_at,
            used_bytes: row.used_bytes,
        }
    }
}

#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct CreateUserRequest {
    pub email: String,
    #[serde(default)]
    pub display_name: String,
    pub password: String,
    #[serde(default)]
    pub is_admin: bool,
    #[serde(default, deserialize_with = "present")]
    #[schema(value_type = Option<i64>)]
    pub quota_bytes: Option<Option<i64>>,
}

#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct UpdateUserRequest {
    pub display_name: Option<String>,
    pub email: Option<String>,
    pub is_admin: Option<bool>,
    pub is_disabled: Option<bool>,
    #[serde(default, deserialize_with = "present")]
    #[schema(value_type = Option<i64>)]
    pub quota_bytes: Option<Option<i64>>,
}

async fn load(database: &Database, user_id: &str) -> AppResult<AdminUserRow> {
    if !is_valid_id(user_id) {
        return Err(AppError::NotFound);
    }
    admin::find_user(&database.writer, user_id)
        .await?
        .ok_or(AppError::NotFound)
}

async fn ensure_another_admin(database: &Database) -> AppResult<()> {
    if admin::count_active_admins(&database.reader).await? <= 1 {
        return Err(AppError::Conflict(
            "The server needs at least one active admin".to_string(),
        ));
    }
    Ok(())
}

fn check_quota(quota_bytes: Option<i64>) -> AppResult<()> {
    if quota_bytes.is_some_and(|bytes| bytes < 0) {
        return Err(AppError::Validation("Quota cannot be negative".to_string()));
    }
    Ok(())
}

pub async fn list(database: &Database, query: Option<&str>) -> AppResult<Vec<AdminUserView>> {
    let pattern = query
        .map(str::trim)
        .filter(|text| !text.is_empty())
        .map(|text| format!("%{}%", escape_like(text)));
    let rows = admin::list_users(&database.reader, pattern.as_deref()).await?;
    Ok(rows.into_iter().map(AdminUserView::from).collect())
}

pub async fn create(database: &Database, settings: &ServerSettings, request: CreateUserRequest) -> AppResult<AdminUserView> {
    let has_custom_quota = request.quota_bytes.is_some();
    let quota_bytes = match request.quota_bytes {
        Some(explicit) => explicit,
        None if request.is_admin => None,
        None => settings.default_user_quota_bytes,
    };
    check_quota(quota_bytes)?;

    let account = NewAccount {
        email: request.email,
        display_name: request.display_name,
        password: request.password,
        is_admin: request.is_admin,
        quota_bytes,
    };
    let created = accounts::create_account(database, account).await?;
    if has_custom_quota {
        users::mark_quota_custom(&database.writer, &created.id).await?;
    }
    Ok(AdminUserView::from(load(database, &created.id).await?))
}

pub async fn update(database: &Database, actor: &User, user_id: &str, request: UpdateUserRequest) -> AppResult<AdminUserView> {
    let current = load(database, user_id).await?;
    let is_self = current.id == actor.id;

    let display_name = match request.display_name.as_deref().map(str::trim) {
        Some(name) if name.is_empty() || name.chars().count() > MAX_DISPLAY_NAME_CHARACTERS => {
            return Err(AppError::Validation(format!(
                "Display name must be between 1 and {MAX_DISPLAY_NAME_CHARACTERS} characters"
            )));
        }
        Some(name) => name.to_string(),
        None => current.display_name.clone(),
    };
    let email = request
        .email
        .as_deref()
        .map(normalize_email)
        .unwrap_or_else(|| current.email.clone());
    if !email.contains('@') || email.chars().any(char::is_whitespace) {
        return Err(AppError::Validation("Enter a valid email address".to_string()));
    }

    let is_admin = request.is_admin.unwrap_or(current.is_admin);
    let is_disabled = request.is_disabled.unwrap_or(current.disabled_at.is_some());
    let quota_bytes = request.quota_bytes.unwrap_or(current.quota_bytes);
    check_quota(quota_bytes)?;

    let loses_admin = current.is_admin && current.disabled_at.is_none() && (!is_admin || is_disabled);
    if loses_admin {
        if is_self {
            return Err(AppError::Validation(
                "You cannot remove your own admin access or disable yourself".to_string(),
            ));
        }
        ensure_another_admin(database).await?;
    }
    if is_self && is_disabled {
        return Err(AppError::Validation("You cannot disable yourself".to_string()));
    }

    let disabled_at = match (current.disabled_at, is_disabled) {
        (Some(existing), true) => Some(existing),
        (None, true) => Some(now_unix()),
        (_, false) => None,
    };

    let fields = UserFields {
        display_name: &display_name,
        email: &email,
        is_admin,
        quota_bytes,
        disabled_at,
    };
    admin::update_user(&database.writer, &current.id, &fields, now_unix())
        .await
        .map_err(|error| {
            if error.as_database_error().is_some_and(|database_error| database_error.is_unique_violation()) {
                AppError::Conflict("A user with this email already exists".to_string())
            } else {
                error.into()
            }
        })?;

    if is_disabled && current.disabled_at.is_none() {
        sessions::delete_for_user(&database.writer, &current.id).await?;
    }

    Ok(AdminUserView::from(load(database, &current.id).await?))
}

pub async fn set_password(database: &Database, user_id: &str, password: String) -> AppResult<()> {
    let user = load(database, user_id).await?;
    accounts::change_password(database, &user.id, password).await
}

pub async fn reset_to_temporary_password(database: &Database, user_id: &str) -> AppResult<String> {
    let user = load(database, user_id).await?;
    let temporary_password = temporary_password::generate();
    accounts::change_password(database, &user.id, temporary_password.clone()).await?;
    users::require_password_change(&database.writer, &user.id, now_unix()).await?;
    Ok(temporary_password)
}

pub async fn sign_out_everywhere(database: &Database, user_id: &str) -> AppResult<()> {
    let user = load(database, user_id).await?;
    sessions::delete_for_user(&database.writer, &user.id).await?;
    Ok(())
}

pub async fn delete(
    database: &Database,
    blob_store: &BlobStore,
    actor: &User,
    user_id: &str,
    transfer_to: Option<&str>,
) -> AppResult<AdminUserRow> {
    let doomed = load(database, user_id).await?;
    if doomed.id == actor.id {
        return Err(AppError::Validation("You cannot delete your own account".to_string()));
    }
    if doomed.is_admin && doomed.disabled_at.is_none() {
        ensure_another_admin(database).await?;
    }

    match transfer_to {
        Some(recipient_id) => transfer_files(database, &doomed, recipient_id).await?,
        None => delete_files(database, blob_store, &doomed.id).await?,
    }

    admin::delete_user(&database.writer, &doomed.id).await?;
    Ok(doomed)
}

async fn transfer_files(database: &Database, doomed: &AdminUserRow, recipient_id: &str) -> AppResult<()> {
    let recipient = load(database, recipient_id).await?;
    if recipient.id == doomed.id {
        return Err(AppError::Validation("Pick a different person to receive the files".to_string()));
    }

    let location = FolderLocation {
        owner: Owner::User(recipient.id.clone()),
        parent_id: None,
    };
    let requested_name = format!("Files from {}", doomed.display_name);
    let folder_name = match plan_name(database, &location, &requested_name, true, OnConflict::KeepBoth, None).await? {
        NamePlan::Use(name) => name,
        NamePlan::Replace(_) | NamePlan::Skip(_) => requested_name,
    };

    let folder_id = new_id();
    let now = now_unix();
    let mut transaction = database.writer.begin().await?;
    let folder = NewNode {
        id: &folder_id,
        owner: &location.owner,
        parent_id: None,
        name: &folder_name,
        kind: KIND_FOLDER,
        category: category::FOLDER,
        current_version_id: None,
        size_bytes: 0,
        mime: None,
        created_by: &recipient.id,
        created_at: now,
    };
    nodes::insert(&mut *transaction, &folder).await?;
    admin::move_root_nodes(&mut *transaction, &doomed.id, &folder_id).await?;
    admin::change_owner(&mut *transaction, &doomed.id, &recipient.id).await?;
    transaction.commit().await?;
    Ok(())
}

async fn delete_files(database: &Database, blob_store: &BlobStore, user_id: &str) -> AppResult<()> {
    let mut transaction = database.writer.begin().await?;
    let blob_ids = admin::blob_ids_owned_by(&mut *transaction, user_id).await?;
    admin::delete_nodes_owned_by(&mut *transaction, user_id).await?;
    transaction.commit().await?;
    remove_unreferenced_blobs(database, blob_store, &blob_ids).await;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Deserialize)]
    struct QuotaPatch {
        #[serde(default, deserialize_with = "present")]
        quota_bytes: Option<Option<i64>>,
    }

    #[test]
    fn missing_and_null_quota_are_different() {
        let missing: QuotaPatch = serde_json::from_str("{}").unwrap();
        let cleared: QuotaPatch = serde_json::from_str(r#"{"quota_bytes": null}"#).unwrap();
        let set: QuotaPatch = serde_json::from_str(r#"{"quota_bytes": 1024}"#).unwrap();

        assert_eq!(missing.quota_bytes, None);
        assert_eq!(cleared.quota_bytes, Some(None));
        assert_eq!(set.quota_bytes, Some(Some(1024)));
    }
}
