use std::net::IpAddr;

use anyhow::anyhow;
use serde::Serialize;
use serde_json::json;
use webauthn_rs::prelude::{
    AuthenticationResult, DiscoverableAuthentication, DiscoverableKey, Passkey, PasskeyAuthentication, PublicKeyCredential,
};

use crate::auth::passkey_ceremonies::PendingSignIn;
use crate::auth::session::CreatedSession;
use crate::clock::now_unix;
use crate::db::audit::AuditEntry;
use crate::db::passkeys::{self, StoredPasskey};
use crate::db::{two_factor, users};
use crate::error::{AppError, AppResult};
use crate::models::user::User;
use crate::services::audit::{self, actions};
use crate::services::login::{
    FAILED_LOGIN_DELAY, pending_second_factor_user, record_second_factor_failure, second_factor_limiter_key, start_session,
};
use crate::services::passkeys::{
    PasskeyChallenge, ceremony_expired, encode_credential_id, is_available, parse_stored, record_audit, relying_party, to_options,
};
use crate::state::AppState;

const PASSWORDLESS_REJECTED: &str = "This passkey could not be used to sign in";

pub struct ClientDetails {
    pub client_ip: IpAddr,
    pub user_agent: Option<String>,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct SecondFactorOptions {
    pub authenticator: bool,
    pub passkey: bool,
}

struct VerifiedPasskey {
    user: User,
    stored: StoredPasskey,
    passkey: Passkey,
    result: AuthenticationResult,
}

async fn record_use(state: &AppState, verified: VerifiedPasskey, client: &ClientDetails) -> AppResult<User> {
    let mut passkey = verified.passkey;
    let updated_json = match passkey.update_credential(&verified.result) {
        Some(true) => Some(
            serde_json::to_string(&passkey).map_err(|error| AppError::Internal(anyhow!("could not save the passkey: {error}")))?,
        ),
        _ => None,
    };
    passkeys::record_use(&state.database.writer, &verified.stored.id, updated_json.as_deref(), now_unix()).await?;
    record_audit(state, &verified.user.id, actions::PASSKEY_USED, client.client_ip, &verified.stored.name).await?;
    Ok(verified.user)
}

async fn find_active_user(state: &AppState, user_id: &str) -> AppResult<Option<User>> {
    Ok(users::find_by_id(&state.database.reader, user_id)
        .await?
        .filter(|user| !user.is_disabled()))
}

pub fn start_passwordless(state: &AppState, client_ip: IpAddr) -> AppResult<PasskeyChallenge> {
    state.login_limits.by_ip.check(&client_ip.to_string())?;
    let (challenge, authentication) = relying_party(state)?
        .start_discoverable_authentication()
        .map_err(|error| AppError::Internal(anyhow!("could not start passkey sign-in: {error}")))?;
    let options = to_options(&challenge)?;
    let ceremony_token = state.passkey_ceremonies.sign_ins.start(PendingSignIn::Passwordless(authentication));
    Ok(PasskeyChallenge { ceremony_token, options })
}

async fn verify_passwordless(
    state: &AppState,
    credential: &PublicKeyCredential,
    authentication: DiscoverableAuthentication,
) -> AppResult<Option<VerifiedPasskey>> {
    let relying_party = relying_party(state)?;
    let Ok((user_handle, credential_bytes)) = relying_party.identify_discoverable_authentication(credential) else {
        return Ok(None);
    };
    let credential_id = encode_credential_id(credential_bytes);
    let user_id = user_handle.to_string();

    let Some(stored) = passkeys::find_by_credential(&state.database.reader, &credential_id)
        .await?
        .filter(|stored| stored.user_id == user_id)
    else {
        return Ok(None);
    };
    let passkey = parse_stored(&stored)?;
    let Ok(result) =
        relying_party.finish_discoverable_authentication(credential, authentication, &[DiscoverableKey::from(&passkey)])
    else {
        return Ok(None);
    };
    let Some(user) = find_active_user(state, &stored.user_id).await? else {
        return Ok(None);
    };
    Ok(Some(VerifiedPasskey {
        user,
        stored,
        passkey,
        result,
    }))
}

pub async fn finish_passwordless(
    state: &AppState,
    ceremony_token: &str,
    credential: &PublicKeyCredential,
    client: ClientDetails,
) -> AppResult<(User, CreatedSession)> {
    let ip_key = client.client_ip.to_string();
    state.login_limits.by_ip.check(&ip_key)?;
    let Some(PendingSignIn::Passwordless(authentication)) = state.passkey_ceremonies.sign_ins.take(ceremony_token) else {
        return Err(ceremony_expired());
    };

    match verify_passwordless(state, credential, authentication).await? {
        Some(verified) => {
            let user = record_use(state, verified, &client).await?;
            let session = start_session(state, &user, client.client_ip, client.user_agent.as_deref()).await?;
            Ok((user, session))
        }
        None => {
            state.login_limits.by_ip.record_failure(&ip_key);
            audit::record(
                &state.database,
                AuditEntry {
                    action: actions::LOGIN_FAILED,
                    client_ip: Some(ip_key),
                    details: Some(json!({ "reason": "passkey_rejected" })),
                    ..Default::default()
                },
            )
            .await?;
            tokio::time::sleep(FAILED_LOGIN_DELAY).await;
            Err(AppError::Validation(PASSWORDLESS_REJECTED.to_string()))
        }
    }
}

pub async fn second_factor_options(state: &AppState, challenge_token: &str) -> AppResult<SecondFactorOptions> {
    let user_id = pending_second_factor_user(state, challenge_token)?;
    let passkey_count = passkeys::count_for_user(&state.database.reader, &user_id).await?;
    Ok(SecondFactorOptions {
        authenticator: two_factor::has_authenticator(&state.database.reader, &user_id).await?,
        passkey: passkey_count > 0 && is_available(state),
    })
}

pub async fn start_second_factor(state: &AppState, challenge_token: &str, client_ip: IpAddr) -> AppResult<PasskeyChallenge> {
    state.login_limits.by_ip.check(&client_ip.to_string())?;
    let user_id = pending_second_factor_user(state, challenge_token)?;
    let stored = passkeys::list_for_user(&state.database.reader, &user_id).await?;
    if stored.is_empty() {
        return Err(AppError::Validation("No passkeys are set up for this account".to_string()));
    }
    let mut user_passkeys = Vec::with_capacity(stored.len());
    for entry in &stored {
        user_passkeys.push(parse_stored(entry)?);
    }

    let (challenge, authentication) = relying_party(state)?
        .start_passkey_authentication(&user_passkeys)
        .map_err(|error| AppError::Internal(anyhow!("could not start passkey sign-in: {error}")))?;
    let options = to_options(&challenge)?;
    let ceremony_token = state
        .passkey_ceremonies
        .sign_ins
        .start(PendingSignIn::SecondFactor { user_id, authentication });
    Ok(PasskeyChallenge { ceremony_token, options })
}

async fn verify_second_factor(
    state: &AppState,
    user: &User,
    credential: &PublicKeyCredential,
    authentication: &PasskeyAuthentication,
) -> AppResult<Option<VerifiedPasskey>> {
    let Ok(result) = relying_party(state)?.finish_passkey_authentication(credential, authentication) else {
        return Ok(None);
    };
    let used_bytes: &[u8] = result.cred_id().as_ref();
    let Some(stored) = passkeys::find_by_credential(&state.database.reader, &encode_credential_id(used_bytes))
        .await?
        .filter(|stored| stored.user_id == user.id)
    else {
        return Ok(None);
    };
    let passkey = parse_stored(&stored)?;
    Ok(Some(VerifiedPasskey {
        user: user.clone(),
        stored,
        passkey,
        result,
    }))
}

pub async fn finish_second_factor(
    state: &AppState,
    challenge_token: &str,
    ceremony_token: &str,
    credential: &PublicKeyCredential,
    client: ClientDetails,
) -> AppResult<(User, CreatedSession)> {
    state.login_limits.by_ip.check(&client.client_ip.to_string())?;
    let user_id = pending_second_factor_user(state, challenge_token)?;
    let limiter_key = second_factor_limiter_key(&user_id);
    state.login_limits.second_factor.check(&limiter_key)?;

    let Some(PendingSignIn::SecondFactor {
        user_id: ceremony_user_id,
        authentication,
    }) = state.passkey_ceremonies.sign_ins.take(ceremony_token)
    else {
        return Err(ceremony_expired());
    };
    if ceremony_user_id != user_id {
        return Err(ceremony_expired());
    }
    let user = find_active_user(state, &user_id).await?.ok_or(AppError::Unauthorized)?;

    match verify_second_factor(state, &user, credential, &authentication).await? {
        Some(verified) => {
            state.login_challenges.finish(challenge_token);
            state.login_limits.second_factor.clear(&limiter_key);
            let user = record_use(state, verified, &client).await?;
            let session = start_session(state, &user, client.client_ip, client.user_agent.as_deref()).await?;
            Ok((user, session))
        }
        None => {
            record_second_factor_failure(state, &user, challenge_token, client.client_ip).await?;
            Err(AppError::Validation("The passkey could not be verified, please try again".to_string()))
        }
    }
}
