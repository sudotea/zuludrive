use std::net::IpAddr;

use serde::{Deserialize, Serialize};

use crate::auth::session::CreatedSession;
use crate::auth::tokens::{generate_token, hash_token};
use crate::clock::now_unix;
use crate::db::audit::AuditEntry;
use crate::db::invites::{self, InviteRecord, NewInvite};
use crate::db::users;
use crate::error::{AppError, AppResult};
use crate::ids::{is_valid_id, new_id};
use crate::models::settings::RegistrationMode;
use crate::models::user::User;
use crate::services::accounts::{self, NewAccount, normalize_email};
use crate::services::audit::{self, actions, target_kinds};
use crate::services::login::start_session;
use crate::services::mail::sender::{self, kinds};
use crate::services::mail::settings as mail_settings;
use crate::services::mail::templates::{self, Branding};
use crate::state::AppState;

const DEFAULT_VALID_DAYS: i64 = 7;
const MAX_VALID_DAYS: i64 = 30;
const SECONDS_PER_DAY: i64 = 86_400;

#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct InviteRequest {
    pub email: Option<String>,
    #[serde(default)]
    pub is_admin: bool,
    pub quota_bytes: Option<i64>,
    pub valid_days: Option<i64>,
    #[serde(default)]
    pub send_email: bool,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct InviteView {
    pub id: String,
    pub email: Option<String>,
    pub is_admin: bool,
    pub quota_bytes: Option<i64>,
    pub created_by_name: Option<String>,
    pub created_at: i64,
    pub expires_at: i64,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct CreatedInvite {
    pub invite: InviteView,
    pub link: Option<String>,
    pub token: String,
    pub was_emailed: bool,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct InviteInfo {
    pub site_name: String,
    pub email: Option<String>,
    pub invited_by: Option<String>,
    pub expires_at: i64,
}

#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct NewAccountDetails {
    pub display_name: String,
    pub email: String,
    pub password: String,
}

impl From<InviteRecord> for InviteView {
    fn from(record: InviteRecord) -> Self {
        Self {
            id: record.id,
            email: record.email,
            is_admin: record.is_admin,
            quota_bytes: record.quota_bytes,
            created_by_name: record.created_by_name,
            created_at: record.created_at,
            expires_at: record.expires_at,
        }
    }
}

fn invite_link(state: &AppState, token: &str) -> Option<String> {
    state
        .config
        .public_url
        .as_deref()
        .map(|url| format!("{}/invite#{token}", url.trim_end_matches('/')))
}

async fn find_by_token(state: &AppState, token: &str) -> AppResult<InviteRecord> {
    invites::find_valid(&state.database.reader, &hash_token(token), now_unix())
        .await?
        .ok_or_else(|| AppError::Validation("This invite has expired or was already used".to_string()))
}

pub async fn create(state: &AppState, admin: &User, request: InviteRequest, client_ip: IpAddr) -> AppResult<CreatedInvite> {
    let email = request
        .email
        .map(|email| normalize_email(&email))
        .filter(|email| !email.is_empty());
    if let Some(email) = &email {
        if !email.contains('@') {
            return Err(AppError::Validation("Enter a valid email address".to_string()));
        }
    }
    if request.quota_bytes.is_some_and(|bytes| bytes < 0) {
        return Err(AppError::Validation("Quota cannot be negative".to_string()));
    }
    let valid_days = request.valid_days.unwrap_or(DEFAULT_VALID_DAYS).clamp(1, MAX_VALID_DAYS);

    let token = generate_token();
    let invite_id = new_id();
    let now = now_unix();
    invites::insert(
        &state.database.writer,
        &NewInvite {
            id: &invite_id,
            token_hash: &hash_token(&token),
            email: email.as_deref(),
            is_admin: request.is_admin,
            quota_bytes: request.quota_bytes.or(state.settings().default_user_quota_bytes),
            created_by: &admin.id,
            created_at: now,
            expires_at: now + valid_days * SECONDS_PER_DAY,
        },
    )
    .await?;

    let link = invite_link(state, &token);
    let was_emailed = match (&email, &link) {
        (Some(recipient), Some(link)) if request.send_email && mail_settings::is_enabled(state).await => {
            let branding = Branding::from_settings(&state.settings());
            let mail = templates::invite(&branding, &admin.display_name, link, valid_days)?;
            sender::send(state, recipient, kinds::INVITE, mail).await.is_ok()
        }
        _ => false,
    };

    audit::record(
        &state.database,
        AuditEntry {
            actor_user_id: Some(&admin.id),
            action: actions::INVITE_CREATED,
            target_kind: Some(target_kinds::USER),
            target_id: Some(&invite_id),
            client_ip: Some(client_ip.to_string()),
            details: Some(serde_json::json!({ "email": email, "is_admin": request.is_admin })),
        },
    )
    .await?;

    let record = invites::find_valid(&state.database.writer, &hash_token(&token), now_unix())
        .await?
        .ok_or(AppError::NotFound)?;
    Ok(CreatedInvite {
        invite: InviteView::from(record),
        link,
        token,
        was_emailed,
    })
}

pub async fn list_pending(state: &AppState) -> AppResult<Vec<InviteView>> {
    let records = invites::list_pending(&state.database.reader, now_unix()).await?;
    Ok(records.into_iter().map(InviteView::from).collect())
}

pub async fn revoke(state: &AppState, admin: &User, invite_id: &str, client_ip: IpAddr) -> AppResult<()> {
    if !is_valid_id(invite_id) || invites::delete_pending(&state.database.writer, invite_id).await? == 0 {
        return Err(AppError::NotFound);
    }
    audit::record(
        &state.database,
        AuditEntry {
            actor_user_id: Some(&admin.id),
            action: actions::INVITE_REVOKED,
            target_kind: Some(target_kinds::USER),
            target_id: Some(invite_id),
            client_ip: Some(client_ip.to_string()),
            ..Default::default()
        },
    )
    .await?;
    Ok(())
}

pub async fn info(state: &AppState, token: &str) -> AppResult<InviteInfo> {
    let record = find_by_token(state, token).await?;
    Ok(InviteInfo {
        site_name: state.settings().site_name,
        email: record.email,
        invited_by: record.created_by_name,
        expires_at: record.expires_at,
    })
}

async fn record_new_account(state: &AppState, user: &User, action: &str, client_ip: IpAddr) -> AppResult<()> {
    audit::record(
        &state.database,
        AuditEntry {
            actor_user_id: Some(&user.id),
            action,
            target_kind: Some(target_kinds::USER),
            target_id: Some(&user.id),
            client_ip: Some(client_ip.to_string()),
            ..Default::default()
        },
    )
    .await?;
    Ok(())
}

pub async fn accept(
    state: &AppState,
    token: &str,
    details: NewAccountDetails,
    client_ip: IpAddr,
    user_agent: Option<&str>,
) -> AppResult<(User, CreatedSession)> {
    let ip_key = format!("invite:{client_ip}");
    state.login_limits.signups.check(&ip_key)?;

    let record = match find_by_token(state, token).await {
        Ok(record) => record,
        Err(error) => {
            state.login_limits.signups.record_failure(&ip_key);
            return Err(error);
        }
    };
    let email = record.email.clone().unwrap_or(details.email);
    if !invites::claim(&state.database.writer, &record.id, now_unix()).await? {
        return Err(AppError::Validation("This invite has expired or was already used".to_string()));
    }

    let created = accounts::create_account(
        &state.database,
        NewAccount {
            email,
            display_name: details.display_name,
            password: details.password,
            is_admin: record.is_admin,
            quota_bytes: record.quota_bytes,
        },
    )
    .await;
    let user = match created {
        Ok(user) => user,
        Err(error) => {
            invites::release(&state.database.writer, &record.id).await?;
            return Err(error);
        }
    };

    if record.quota_bytes != state.settings().default_user_quota_bytes {
        users::mark_quota_custom(&state.database.writer, &user.id).await?;
    }
    invites::record_user(&state.database.writer, &record.id, &user.id).await?;
    record_new_account(state, &user, actions::INVITE_ACCEPTED, client_ip).await?;
    let session = start_session(state, &user, client_ip, user_agent).await?;
    Ok((user, session))
}

pub async fn sign_up(
    state: &AppState,
    details: NewAccountDetails,
    client_ip: IpAddr,
    user_agent: Option<&str>,
) -> AppResult<(User, CreatedSession)> {
    let settings = state.settings();
    if settings.registration_mode != RegistrationMode::Open || !settings.password_login_enabled {
        return Err(AppError::Forbidden("Sign-up is closed on this server. Ask an admin for an invite.".to_string()));
    }
    let ip_key = format!("signup:{client_ip}");
    state.login_limits.signups.check(&ip_key)?;
    state.login_limits.signups.record_failure(&ip_key);

    let user = accounts::create_account(
        &state.database,
        NewAccount {
            email: details.email,
            display_name: details.display_name,
            password: details.password,
            is_admin: false,
            quota_bytes: settings.default_user_quota_bytes,
        },
    )
    .await?;
    record_new_account(state, &user, actions::SIGNUP_COMPLETED, client_ip).await?;
    let session = start_session(state, &user, client_ip, user_agent).await?;
    Ok((user, session))
}
