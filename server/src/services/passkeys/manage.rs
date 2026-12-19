use std::net::IpAddr;

use serde::{Deserialize, Serialize};

use crate::clock::now_unix;
use crate::db::{passkeys, two_factor};
use crate::error::{AppError, AppResult};
use crate::models::user::User;
use crate::services::audit::actions;
use crate::services::passkeys::registration::clean_name;
use crate::services::passkeys::{PasskeySummary, is_available, record_audit};
use crate::services::profile::account::verify_current_password;
use crate::state::AppState;

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct PasskeyList {
    pub available: bool,
    pub passkeys: Vec<PasskeySummary>,
}

#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct RenameRequest {
    pub name: String,
}

#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct RemoveRequest {
    pub password: Option<String>,
}

pub async fn list(state: &AppState, user: &User) -> AppResult<PasskeyList> {
    let stored = passkeys::list_for_user(&state.database.reader, &user.id).await?;
    Ok(PasskeyList {
        available: is_available(state),
        passkeys: stored.iter().map(PasskeySummary::from).collect(),
    })
}

async fn find_name(state: &AppState, user: &User, passkey_id: &str) -> AppResult<String> {
    passkeys::list_for_user(&state.database.reader, &user.id)
        .await?
        .into_iter()
        .find(|stored| stored.id == passkey_id)
        .map(|stored| stored.name)
        .ok_or(AppError::NotFound)
}

pub async fn rename(
    state: &AppState,
    user: &User,
    passkey_id: &str,
    request: RenameRequest,
    client_ip: IpAddr,
) -> AppResult<()> {
    let name = clean_name(&request.name)?;
    if !passkeys::rename(&state.database.writer, &user.id, passkey_id, &name).await? {
        return Err(AppError::NotFound);
    }
    record_audit(state, &user.id, actions::PASSKEY_RENAMED, client_ip, &name).await
}

async fn ensure_not_last_required_factor(state: &AppState, user: &User) -> AppResult<()> {
    if !state.settings().two_factor_requirement.applies_to(user.is_admin) {
        return Ok(());
    }
    let passkey_count = passkeys::count_for_user(&state.database.reader, &user.id).await?;
    let has_authenticator = two_factor::has_authenticator(&state.database.reader, &user.id).await?;
    if passkey_count <= 1 && !has_authenticator {
        return Err(AppError::Forbidden(
            "Two-step sign-in is required on this server. Add another passkey or an authenticator app before removing this one."
                .to_string(),
        ));
    }
    Ok(())
}

pub async fn remove(
    state: &AppState,
    user: &User,
    passkey_id: &str,
    request: RemoveRequest,
    client_ip: IpAddr,
) -> AppResult<()> {
    verify_current_password(user, request.password).await?;
    let name = find_name(state, user, passkey_id).await?;
    ensure_not_last_required_factor(state, user).await?;
    if !passkeys::delete(&state.database.writer, &user.id, passkey_id, now_unix()).await? {
        return Err(AppError::NotFound);
    }
    record_audit(state, &user.id, actions::PASSKEY_REMOVED, client_ip, &name).await
}
