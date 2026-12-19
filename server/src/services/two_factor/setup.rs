use std::net::IpAddr;

use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::auth::totp;
use crate::clock::now_unix;
use crate::db::{passkeys, two_factor};
use crate::error::{AppError, AppResult};
use crate::models::user::User;
use crate::services::audit::{self, ActionRecord, actions, target_kinds};
use crate::services::profile::account::verify_current_password;
use crate::services::two_factor::{recovery_codes, setup_required};
use crate::state::AppState;

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct TwoFactorStatus {
    pub enabled: bool,
    pub authenticator_enabled: bool,
    pub passkey_count: i64,
    pub required: bool,
    pub recovery_codes_remaining: i64,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct AuthenticatorSetup {
    pub secret: String,
    pub provisioning_url: String,
    pub qr_code_svg: String,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct RecoveryCodes {
    pub recovery_codes: Vec<String>,
}

#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct CodeConfirmation {
    pub code: String,
}

#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct PasswordConfirmation {
    pub password: String,
}

async fn record_audit(state: &AppState, user: &User, action: &str, client_ip: IpAddr) -> AppResult<()> {
    audit::record_action(
        &state.database,
        ActionRecord {
            actor_user_id: &user.id,
            action,
            target_kind: target_kinds::USER,
            target_id: &user.id,
            client_ip,
            details: json!({}),
        },
    )
    .await?;
    Ok(())
}

pub async fn status(state: &AppState, user: &User) -> AppResult<TwoFactorStatus> {
    let remaining = two_factor::count_unused_recovery_codes(&state.database.reader, &user.id).await?;
    Ok(TwoFactorStatus {
        enabled: user.has_two_factor(),
        authenticator_enabled: two_factor::has_authenticator(&state.database.reader, &user.id).await?,
        passkey_count: passkeys::count_for_user(&state.database.reader, &user.id).await?,
        required: state.settings().two_factor_requirement.applies_to(user.is_admin),
        recovery_codes_remaining: remaining,
    })
}

async fn ensure_no_authenticator(state: &AppState, user: &User) -> AppResult<()> {
    if two_factor::has_authenticator(&state.database.reader, &user.id).await? {
        return Err(AppError::Conflict("An authenticator app is already set up".to_string()));
    }
    Ok(())
}

pub async fn begin(state: &AppState, user: &User) -> AppResult<AuthenticatorSetup> {
    ensure_no_authenticator(state, user).await?;

    let secret = totp::generate_secret();
    let secret_encrypted = state.secret_key.encrypt(&secret, &user.id)?;
    two_factor::save_pending_totp(&state.database.writer, &user.id, &secret_encrypted, now_unix()).await?;

    let provisioning_url = totp::provisioning_url(&secret, &state.settings().site_name, &user.email);
    let qr_code_svg = totp::qr_code_svg(&provisioning_url)?;
    Ok(AuthenticatorSetup {
        secret: totp::encode_secret(&secret),
        provisioning_url,
        qr_code_svg,
    })
}

pub async fn confirm(
    state: &AppState,
    user: &User,
    confirmation: CodeConfirmation,
    client_ip: IpAddr,
) -> AppResult<RecoveryCodes> {
    ensure_no_authenticator(state, user).await?;
    let totp_record = two_factor::find_totp(&state.database.writer, &user.id)
        .await?
        .ok_or_else(|| AppError::Validation("Start the setup again".to_string()))?;

    let secret = state.secret_key.decrypt(&totp_record.secret_encrypted, &user.id)?;
    let now = now_unix();
    let step = totp::matching_step(&secret, &confirmation.code, now, totp_record.last_used_step)
        .ok_or(AppError::InvalidSecondFactor)?;

    let codes = recovery_codes::generate();
    two_factor::enable(&state.database.writer, &user.id, step, &codes.stored, now).await?;
    record_audit(state, user, actions::TWO_FACTOR_ENABLED, client_ip).await?;
    Ok(RecoveryCodes { recovery_codes: codes.plain })
}

pub async fn disable(
    state: &AppState,
    user: &User,
    confirmation: PasswordConfirmation,
    client_ip: IpAddr,
) -> AppResult<()> {
    verify_current_password(user, Some(confirmation.password)).await?;
    let has_passkeys = passkeys::count_for_user(&state.database.reader, &user.id).await? > 0;
    if state.settings().two_factor_requirement.applies_to(user.is_admin) && !has_passkeys {
        return Err(AppError::Forbidden(
            "Two-step sign-in is required on this server. Add a passkey before turning off the authenticator app.".to_string(),
        ));
    }
    if !two_factor::has_authenticator(&state.database.reader, &user.id).await? {
        return Ok(());
    }
    two_factor::disable_authenticator(&state.database.writer, &user.id, now_unix()).await?;
    record_audit(state, user, actions::TWO_FACTOR_DISABLED, client_ip).await
}

pub async fn regenerate_codes(
    state: &AppState,
    user: &User,
    confirmation: PasswordConfirmation,
    client_ip: IpAddr,
) -> AppResult<RecoveryCodes> {
    verify_current_password(user, Some(confirmation.password)).await?;
    if !user.has_two_factor() {
        return Err(AppError::Validation("Turn on two-step sign-in first".to_string()));
    }
    let codes = recovery_codes::generate();
    two_factor::replace_recovery_codes(&state.database.writer, &user.id, &codes.stored, now_unix()).await?;
    record_audit(state, user, actions::RECOVERY_CODES_REGENERATED, client_ip).await?;
    Ok(RecoveryCodes { recovery_codes: codes.plain })
}

pub fn is_setup_required(state: &AppState, user: &User) -> bool {
    setup_required(user, &state.settings())
}
