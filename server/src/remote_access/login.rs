use std::net::IpAddr;

use serde_json::json;

use crate::auth::password;
use crate::clock::now_unix;
use crate::db::audit::AuditEntry;
use crate::db::{sftp_access, users};
use crate::models::user::User;
use crate::services::accounts::normalize_email;
use crate::services::audit::{self, actions};
use crate::state::AppState;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Protocol {
    Sftp,
    WebDav,
}

impl Protocol {
    fn succeeded_action(self) -> &'static str {
        match self {
            Self::Sftp => actions::SFTP_LOGIN_SUCCEEDED,
            Self::WebDav => actions::WEBDAV_LOGIN_SUCCEEDED,
        }
    }

    fn failed_action(self) -> &'static str {
        match self {
            Self::Sftp => actions::SFTP_LOGIN_FAILED,
            Self::WebDav => actions::WEBDAV_LOGIN_FAILED,
        }
    }

    fn allows_account_password(self, state: &AppState) -> bool {
        match self {
            Self::Sftp => state.config.sftp.allow_passwords,
            Self::WebDav => state.config.webdav.allow_passwords,
        }
    }
}

pub enum Method {
    Password,
    AppPassword,
    Key,
}

impl Method {
    fn label(&self) -> &'static str {
        match self {
            Self::Password => "password",
            Self::AppPassword => "app_password",
            Self::Key => "ssh_key",
        }
    }
}

async fn record(
    state: &AppState,
    protocol: Protocol,
    user: Option<&User>,
    email: &str,
    client_ip: IpAddr,
    method: Option<&Method>,
) {
    let entry = AuditEntry {
        actor_user_id: user.map(|user| user.id.as_str()),
        action: if method.is_some() { protocol.succeeded_action() } else { protocol.failed_action() },
        client_ip: Some(client_ip.to_string()),
        details: Some(json!({ "email": email, "method": method.map(Method::label) })),
        ..Default::default()
    };
    if let Err(error) = audit::record(&state.database, entry).await {
        tracing::warn!(%error, ?protocol, "failed to record a remote access login");
    }
}

fn limits_allow(state: &AppState, email: &str, client_ip: IpAddr) -> bool {
    state.login_limits.by_ip.check(&client_ip.to_string()).is_ok() && state.login_limits.by_account.check(email).is_ok()
}

fn record_failure(state: &AppState, email: &str, client_ip: IpAddr) {
    state.login_limits.by_ip.record_failure(&client_ip.to_string());
    state.login_limits.by_account.record_failure(email);
}

async fn active_user(state: &AppState, email: &str) -> Option<User> {
    users::find_by_email(&state.database.reader, email)
        .await
        .ok()
        .flatten()
        .filter(|user| !user.is_disabled())
}

pub async fn by_password(state: &AppState, protocol: Protocol, username: &str, secret: &str, client_ip: IpAddr) -> Option<User> {
    let email = normalize_email(username);
    if !limits_allow(state, &email, client_ip) || secret.len() > password::MAX_PASSWORD_BYTES {
        return None;
    }
    let user = active_user(state, &email).await;

    let mut method = None;
    if let Some(user) = &user {
        if let Ok(hashes) = sftp_access::app_password_hashes(&state.database.reader, &user.id).await {
            for stored in hashes {
                if password::verify_password(secret.to_string(), Some(stored.password_hash)).await.unwrap_or(false) {
                    let _ = sftp_access::touch_app_password(&state.database.writer, &stored.id, now_unix()).await;
                    method = Some(Method::AppPassword);
                    break;
                }
            }
        }
        let account_password_allowed =
            protocol.allows_account_password(state)
                && !user.has_two_factor()
                && !user.needs_new_password(state.settings().password_max_age_days, now_unix());
        if method.is_none()
            && account_password_allowed
            && password::verify_password(secret.to_string(), user.password_hash.clone()).await.unwrap_or(false)
        {
            method = Some(Method::Password);
        }
    } else {
        let _ = password::verify_password(secret.to_string(), None).await;
    }

    match (user, method) {
        (Some(user), Some(method)) => {
            state.login_limits.by_account.clear(&email);
            record(state, protocol, Some(&user), &email, client_ip, Some(&method)).await;
            Some(user)
        }
        (user, _) => {
            record_failure(state, &email, client_ip);
            record(state, protocol, user.as_ref(), &email, client_ip, None).await;
            None
        }
    }
}

pub async fn by_key(state: &AppState, username: &str, fingerprint: &str, client_ip: IpAddr) -> Option<User> {
    let email = normalize_email(username);
    if !limits_allow(state, &email, client_ip) {
        return None;
    }
    let owner = sftp_access::key_owner(&state.database.reader, fingerprint).await.ok().flatten();
    let user = active_user(state, &email).await;

    match (owner, user) {
        (Some((key_id, owner_id)), Some(user)) if owner_id == user.id => {
            let _ = sftp_access::touch_key(&state.database.writer, &key_id, now_unix()).await;
            state.login_limits.by_account.clear(&email);
            record(state, Protocol::Sftp, Some(&user), &email, client_ip, Some(&Method::Key)).await;
            Some(user)
        }
        _ => None,
    }
}
