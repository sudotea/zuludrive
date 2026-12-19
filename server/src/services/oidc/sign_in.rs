use std::net::IpAddr;

use crate::auth::oidc_flow::{FlowPurpose, NewFlow};
use crate::auth::session::CreatedSession;
use crate::auth::tokens::generate_token;
use crate::clock::now_unix;
use crate::db::audit::AuditEntry;
use crate::db::{identities, users};
use crate::error::{AppError, AppResult};
use crate::ids::new_id;
use crate::models::user::User;
use crate::services::accounts::{self, NewPasswordlessAccount};
use crate::services::audit::{self, actions, target_kinds};
use crate::services::login::start_session;
use crate::services::oidc::provider::{self, VerifiedIdentity};
use crate::state::AppState;
use crate::config::OidcProviderConfig;

pub struct StartedFlow {
    pub authorize_url: String,
    pub browser_binding: String,
}

pub enum SignInOutcome {
    SignedIn { session: CreatedSession },
    SecondFactorRequired { challenge_token: String },
}

pub struct CallbackContext {
    pub client_ip: IpAddr,
    pub user_agent: Option<String>,
}

pub async fn begin(state: &AppState, provider_id: &str, purpose: FlowPurpose) -> AppResult<StartedFlow> {
    let provider = &provider::find(&state.config, &state.oidc, provider_id)?;
    let start = provider::start(&state.config, &state.oidc, provider).await?;
    let browser_binding = generate_token();

    state.oidc.pending_flows.insert(NewFlow {
        state: start.state,
        provider_id: provider.id.clone(),
        pkce_verifier: start.pkce_verifier,
        nonce: start.nonce,
        purpose,
        browser_binding: browser_binding.clone(),
    });

    Ok(StartedFlow {
        authorize_url: start.authorize_url,
        browser_binding,
    })
}

async fn create_account_for(
    state: &AppState,
    provider: &OidcProviderConfig,
    identity: &VerifiedIdentity,
    client_ip: IpAddr,
) -> AppResult<User> {
    let email = identity
        .email
        .clone()
        .filter(|_| identity.email_verified)
        .ok_or_else(|| AppError::Validation(format!("{} did not share a verified email address", provider.display_name)))?;

    if users::find_by_email(&state.database.reader, &email).await?.is_some() {
        return Err(AppError::Validation(format!(
            "An account with {email} already exists. Sign in with your password, then link {} in Settings.",
            provider.display_name
        )));
    }

    let user = accounts::create_passwordless_account(
        &state.database,
        NewPasswordlessAccount {
            email,
            display_name: identity.name.clone().unwrap_or_default(),
            quota_bytes: state.settings().default_user_quota_bytes,
        },
    )
    .await?;

    identities::insert(
        &state.database.writer,
        &identities::NewIdentity {
            id: &new_id(),
            user_id: &user.id,
            provider: &provider.id,
            subject: &identity.subject,
            email: identity.email.as_deref(),
            created_at: now_unix(),
        },
    )
    .await?;

    audit::record(
        &state.database,
        AuditEntry {
            actor_user_id: Some(&user.id),
            action: actions::OIDC_ACCOUNT_CREATED,
            target_kind: Some(target_kinds::USER),
            target_id: Some(&user.id),
            client_ip: Some(client_ip.to_string()),
            details: Some(serde_json::json!({ "provider": provider.id })),
        },
    )
    .await?;

    Ok(user)
}

async fn find_or_create_user(
    state: &AppState,
    provider: &OidcProviderConfig,
    identity: &VerifiedIdentity,
    client_ip: IpAddr,
) -> AppResult<User> {
    if let Some(linked) = identities::find_by_subject(&state.database.reader, &provider.id, &identity.subject).await? {
        identities::record_use(&state.database.writer, &linked.id, identity.email.as_deref(), now_unix()).await?;
        return users::find_by_id(&state.database.reader, &linked.user_id)
            .await?
            .ok_or(AppError::NotFound);
    }

    if provider.auto_create_accounts {
        return create_account_for(state, provider, identity, client_ip).await;
    }

    Err(AppError::Validation(format!(
        "No account is linked to this {} sign-in. Sign in with your password, then link it in Settings.",
        provider.display_name
    )))
}

pub async fn sign_in(
    state: &AppState,
    provider: &OidcProviderConfig,
    identity: VerifiedIdentity,
    context: CallbackContext,
) -> AppResult<SignInOutcome> {
    let user = find_or_create_user(state, provider, &identity, context.client_ip).await?;
    if user.is_disabled() {
        return Err(AppError::Validation("This account is disabled".to_string()));
    }

    if user.has_two_factor() {
        let challenge_token = state.login_challenges.start(&user.id);
        return Ok(SignInOutcome::SecondFactorRequired { challenge_token });
    }

    let session = start_session(state, &user, context.client_ip, context.user_agent.as_deref()).await?;
    Ok(SignInOutcome::SignedIn { session })
}
