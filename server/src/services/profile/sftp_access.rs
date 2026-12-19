use std::net::IpAddr;

use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::auth::password;
use crate::clock::now_unix;
use crate::db::sftp_access::{self, AppPasswordRow, NewSshKey, SshKeyRow};
use crate::error::{AppError, AppResult};
use crate::ids::{is_valid_id, new_id};
use crate::models::user::User;
use crate::services::admin::temporary_password;
use crate::services::audit::{self, ActionRecord, actions, target_kinds};
use crate::sftp::keys;
use crate::state::AppState;

const MAX_NAME_CHARACTERS: usize = 60;
const MAX_KEYS_PER_USER: usize = 20;
const MAX_APP_PASSWORDS_PER_USER: usize = 20;
const DEFAULT_HOST: &str = "your-server";

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct SftpAccess {
    pub is_enabled: bool,
    pub host: String,
    pub port: u16,
    pub username: String,
    pub host_fingerprint: Option<String>,
    pub allows_account_password: bool,
    pub keys: Vec<SshKeyRow>,
    pub app_passwords: Vec<AppPasswordRow>,
}

#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct NewKeyRequest {
    pub name: String,
    pub public_key: String,
}

#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct NewAppPasswordRequest {
    pub name: String,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct CreatedAppPassword {
    pub id: String,
    pub password: String,
}

fn clean_name(name: &str, fallback: &str) -> AppResult<String> {
    let trimmed = name.trim();
    if trimmed.chars().count() > MAX_NAME_CHARACTERS {
        return Err(AppError::Validation(format!("Names must be at most {MAX_NAME_CHARACTERS} characters")));
    }
    Ok(if trimmed.is_empty() { fallback.to_string() } else { trimmed.to_string() })
}

fn server_host(state: &AppState) -> String {
    state
        .config
        .public_url
        .as_deref()
        .and_then(|url| url.split("://").nth(1))
        .and_then(|rest| rest.split(['/', ':']).next())
        .filter(|host| !host.is_empty())
        .unwrap_or(DEFAULT_HOST)
        .to_string()
}

async fn record(state: &AppState, user: &User, action: &str, client_ip: IpAddr, details: serde_json::Value) -> AppResult<()> {
    audit::record_action(
        &state.database,
        ActionRecord {
            actor_user_id: &user.id,
            action,
            target_kind: target_kinds::USER,
            target_id: &user.id,
            client_ip,
            details,
        },
    )
    .await?;
    Ok(())
}

pub async fn overview(state: &AppState, user: &User) -> AppResult<SftpAccess> {
    let sftp = &state.config.sftp;
    Ok(SftpAccess {
        is_enabled: sftp.enabled,
        host: server_host(state),
        port: sftp.bind_address.port(),
        username: user.email.clone(),
        host_fingerprint: state.sftp_fingerprint.clone(),
        allows_account_password: sftp.allow_passwords && !user.has_two_factor(),
        keys: sftp_access::list_keys(&state.database.reader, &user.id).await?,
        app_passwords: sftp_access::list_app_passwords(&state.database.reader, &user.id).await?,
    })
}

pub async fn add_key(state: &AppState, user: &User, request: NewKeyRequest, client_ip: IpAddr) -> AppResult<()> {
    let parsed = keys::parse_public_key(&request.public_key).map_err(|error| AppError::Validation(error.to_string()))?;
    if sftp_access::list_keys(&state.database.reader, &user.id).await?.len() >= MAX_KEYS_PER_USER {
        return Err(AppError::Validation(format!("You can add at most {MAX_KEYS_PER_USER} keys")));
    }
    let name = clean_name(&request.name, "SSH key")?;
    let inserted = sftp_access::insert_key(
        &state.database.writer,
        &NewSshKey {
            id: &new_id(),
            user_id: &user.id,
            name: &name,
            public_key: &parsed.openssh,
            fingerprint: &parsed.fingerprint,
            created_at: now_unix(),
        },
    )
    .await;
    if let Err(error) = inserted {
        if error.as_database_error().is_some_and(|database_error| database_error.is_unique_violation()) {
            return Err(AppError::Conflict("This key is already added to an account".to_string()));
        }
        return Err(error.into());
    }
    record(state, user, actions::SSH_KEY_ADDED, client_ip, json!({ "fingerprint": parsed.fingerprint })).await
}

pub async fn remove_key(state: &AppState, user: &User, key_id: &str, client_ip: IpAddr) -> AppResult<()> {
    if !is_valid_id(key_id) || sftp_access::delete_key(&state.database.writer, &user.id, key_id).await? == 0 {
        return Err(AppError::NotFound);
    }
    record(state, user, actions::SSH_KEY_REMOVED, client_ip, json!({})).await
}

pub async fn create_app_password(
    state: &AppState,
    user: &User,
    request: NewAppPasswordRequest,
    client_ip: IpAddr,
) -> AppResult<CreatedAppPassword> {
    if sftp_access::list_app_passwords(&state.database.reader, &user.id).await?.len() >= MAX_APP_PASSWORDS_PER_USER {
        return Err(AppError::Validation(format!("You can have at most {MAX_APP_PASSWORDS_PER_USER} app passwords")));
    }
    let name = clean_name(&request.name, "App password")?;
    let secret = temporary_password::generate();
    let hash = password::hash_password(secret.clone()).await?;
    let id = new_id();
    sftp_access::insert_app_password(&state.database.writer, &id, &user.id, &name, &hash, now_unix()).await?;
    record(state, user, actions::APP_PASSWORD_CREATED, client_ip, json!({ "name": name })).await?;
    Ok(CreatedAppPassword { id, password: secret })
}

pub async fn revoke_app_password(state: &AppState, user: &User, password_id: &str, client_ip: IpAddr) -> AppResult<()> {
    if !is_valid_id(password_id) || sftp_access::delete_app_password(&state.database.writer, &user.id, password_id).await? == 0 {
        return Err(AppError::NotFound);
    }
    record(state, user, actions::APP_PASSWORD_REVOKED, client_ip, json!({})).await
}
