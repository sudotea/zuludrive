use std::net::IpAddr;
use std::time::Duration;

use serde_json::json;

use crate::auth::password::{self, MAX_PASSWORD_BYTES};
use crate::auth::session::{self, CreatedSession};
use crate::clock::now_unix;
use crate::db::audit::AuditEntry;
use crate::db::users;
use crate::error::{AppError, AppResult};
use crate::models::user::User;
use crate::services::accounts::normalize_email;
use crate::services::audit::{self, actions, target_kinds};
use crate::services::two_factor::verify::{self, UsedFactor};
use crate::state::AppState;

pub const FAILED_LOGIN_DELAY: Duration = Duration::from_millis(750);

pub struct LoginRequest {
    pub email: String,
    pub password: String,
    pub client_ip: IpAddr,
    pub user_agent: Option<String>,
}

pub enum LoginOutcome {
    SignedIn { user: User, session: CreatedSession },
    SecondFactorRequired { challenge_token: String },
}

pub struct SecondFactorRequest {
    pub challenge_token: String,
    pub code: String,
    pub client_ip: IpAddr,
    pub user_agent: Option<String>,
}

pub async fn login(state: &AppState, request: LoginRequest) -> AppResult<LoginOutcome> {
    let email = normalize_email(&request.email);
    let ip_key = request.client_ip.to_string();

    state.login_limits.by_ip.check(&ip_key)?;
    state.login_limits.by_account.check(&email)?;

    let user = users::find_by_email(&state.database.reader, &email).await?;
    let stored_hash = user.as_ref().and_then(|user| user.password_hash.clone());
    let password_matches = request.password.len() <= MAX_PASSWORD_BYTES
        && password::verify_password(request.password, stored_hash).await?;

    match user {
        Some(user) if password_matches && !user.is_disabled() => {
            state.login_limits.by_account.clear(&email);
            if !user.is_admin && !state.settings().password_login_enabled {
                return Err(AppError::Forbidden(
                    "Password sign-in is turned off. Use one of the sign-in buttons instead.".to_string(),
                ));
            }
            if user.has_two_factor() {
                let challenge_token = state.login_challenges.start(&user.id);
                return Ok(LoginOutcome::SecondFactorRequired { challenge_token });
            }
            let session =
                start_session(state, &user, request.client_ip, request.user_agent.as_deref()).await?;
            Ok(LoginOutcome::SignedIn { user, session })
        }
        user => {
            state.login_limits.by_ip.record_failure(&ip_key);
            state.login_limits.by_account.record_failure(&email);

            let reason = match &user {
                None => "unknown_email",
                Some(user) if user.is_disabled() => "account_disabled",
                Some(_) => "wrong_password",
            };

            audit::record(
                &state.database,
                AuditEntry {
                    actor_user_id: user.as_ref().map(|user| user.id.as_str()),
                    action: actions::LOGIN_FAILED,
                    client_ip: Some(ip_key),
                    details: Some(json!({ "email": email, "reason": reason })),
                    ..Default::default()
                },
            )
            .await?;

            tokio::time::sleep(FAILED_LOGIN_DELAY).await;
            Err(AppError::InvalidCredentials)
        }
    }
}

pub async fn complete_second_factor(state: &AppState, request: SecondFactorRequest) -> AppResult<(User, CreatedSession)> {
    let ip_key = request.client_ip.to_string();
    state.login_limits.by_ip.check(&ip_key)?;

    let user_id = pending_second_factor_user(state, &request.challenge_token)?;
    let limiter_key = second_factor_limiter_key(&user_id);
    state.login_limits.second_factor.check(&limiter_key)?;

    let user = users::find_by_id(&state.database.reader, &user_id)
        .await?
        .filter(|user| !user.is_disabled())
        .ok_or(AppError::Unauthorized)?;

    match verify::check_code(state, &user, &request.code).await {
        Ok(used_factor) => {
            state.login_challenges.finish(&request.challenge_token);
            state.login_limits.second_factor.clear(&limiter_key);
            if matches!(used_factor, UsedFactor::RecoveryCode) {
                audit::record(
                    &state.database,
                    AuditEntry {
                        actor_user_id: Some(&user.id),
                        action: actions::RECOVERY_CODE_USED,
                        target_kind: Some(target_kinds::USER),
                        target_id: Some(&user.id),
                        client_ip: Some(ip_key),
                        ..Default::default()
                    },
                )
                .await?;
            }
            let session = start_session(state, &user, request.client_ip, request.user_agent.as_deref()).await?;
            Ok((user, session))
        }
        Err(AppError::InvalidSecondFactor) => {
            record_second_factor_failure(state, &user, &request.challenge_token, request.client_ip).await?;
            Err(AppError::InvalidSecondFactor)
        }
        Err(error) => Err(error),
    }
}

pub fn second_factor_limiter_key(user_id: &str) -> String {
    format!("second-factor:{user_id}")
}

pub fn pending_second_factor_user(state: &AppState, challenge_token: &str) -> AppResult<String> {
    state
        .login_challenges
        .user_for(challenge_token)
        .ok_or_else(|| AppError::Validation("This sign-in has expired, please start again".to_string()))
}

pub async fn record_second_factor_failure(
    state: &AppState,
    user: &User,
    challenge_token: &str,
    client_ip: IpAddr,
) -> AppResult<()> {
    let ip_key = client_ip.to_string();
    state.login_challenges.record_failure(challenge_token);
    state.login_limits.second_factor.record_failure(&second_factor_limiter_key(&user.id));
    state.login_limits.by_ip.record_failure(&ip_key);
    audit::record(
        &state.database,
        AuditEntry {
            actor_user_id: Some(&user.id),
            action: actions::LOGIN_FAILED,
            client_ip: Some(ip_key),
            details: Some(json!({ "email": user.email, "reason": "wrong_second_factor" })),
            ..Default::default()
        },
    )
    .await?;
    tokio::time::sleep(FAILED_LOGIN_DELAY).await;
    Ok(())
}

pub async fn start_session(
    state: &AppState,
    user: &User,
    client_ip: IpAddr,
    user_agent: Option<&str>,
) -> AppResult<CreatedSession> {
    let session = session::create(state, &user.id, client_ip, user_agent).await?;
    users::record_login(&state.database.writer, &user.id, now_unix()).await?;

    audit::record(
        &state.database,
        AuditEntry {
            actor_user_id: Some(&user.id),
            action: actions::LOGIN_SUCCEEDED,
            client_ip: Some(client_ip.to_string()),
            ..Default::default()
        },
    )
    .await?;

    Ok(session)
}
