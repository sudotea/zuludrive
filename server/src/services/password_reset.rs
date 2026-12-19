use std::net::IpAddr;

use crate::auth::tokens::{generate_token, hash_token};
use crate::clock::now_unix;
use crate::db::audit::AuditEntry;
use crate::db::{password_resets, users};
use crate::error::{AppError, AppResult};
use crate::services::accounts::{self, normalize_email};
use crate::services::audit::{self, actions, target_kinds};
use crate::services::mail::sender::{self, kinds};
use crate::services::mail::settings as mail_settings;
use crate::services::mail::templates::{self, Branding};
use crate::state::AppState;

const TOKEN_LIFETIME_SECONDS: i64 = 60 * 60;

pub async fn is_available(state: &AppState) -> bool {
    state.config.public_url.is_some() && mail_settings::is_enabled(state).await
}

pub async fn request(state: &AppState, email: &str, client_ip: IpAddr) -> AppResult<()> {
    let email = normalize_email(email);
    let ip_key = format!("reset-ip:{client_ip}");
    let email_key = format!("reset-email:{email}");
    state.login_limits.password_reset.check(&ip_key)?;
    state.login_limits.password_reset.check(&email_key)?;
    state.login_limits.password_reset.record_failure(&ip_key);
    state.login_limits.password_reset.record_failure(&email_key);

    let Some(public_url) = state.config.public_url.clone() else {
        return Ok(());
    };
    if !mail_settings::is_enabled(state).await {
        return Ok(());
    }
    let Some(user) = users::find_by_email(&state.database.reader, &email).await? else {
        return Ok(());
    };
    if user.is_disabled() {
        return Ok(());
    }

    let token = generate_token();
    let now = now_unix();
    password_resets::replace_for_user(
        &state.database.writer,
        &user.id,
        &hash_token(&token),
        now + TOKEN_LIFETIME_SECONDS,
        now,
    )
    .await?;

    let branding = Branding::from_settings(&state.settings());
    let link = format!("{}/reset-password#{token}", public_url.trim_end_matches('/'));
    let mail = templates::password_reset(&branding, &user.email, &link)?;
    sender::send_in_background(state.clone(), user.email.clone(), kinds::PASSWORD_RESET, mail);

    audit::record(
        &state.database,
        AuditEntry {
            actor_user_id: Some(&user.id),
            action: actions::PASSWORD_RESET_REQUESTED,
            target_kind: Some(target_kinds::USER),
            target_id: Some(&user.id),
            client_ip: Some(client_ip.to_string()),
            ..Default::default()
        },
    )
    .await?;
    Ok(())
}

pub async fn complete(state: &AppState, token: &str, new_password: String, client_ip: IpAddr) -> AppResult<()> {
    let ip_key = format!("reset-ip:{client_ip}");
    state.login_limits.password_reset.check(&ip_key)?;

    let Some(user_id) = password_resets::take_valid(&state.database.writer, &hash_token(token), now_unix()).await?
    else {
        state.login_limits.password_reset.record_failure(&ip_key);
        return Err(AppError::Validation(
            "This reset link has expired or was already used. Ask for a new one.".to_string(),
        ));
    };

    accounts::change_password(&state.database, &user_id, new_password).await?;
    audit::record(
        &state.database,
        AuditEntry {
            actor_user_id: Some(&user_id),
            action: actions::PASSWORD_RESET_COMPLETED,
            target_kind: Some(target_kinds::USER),
            target_id: Some(&user_id),
            client_ip: Some(client_ip.to_string()),
            ..Default::default()
        },
    )
    .await?;
    Ok(())
}
