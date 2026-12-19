use std::time::{Duration, Instant};

use anyhow::anyhow;
use openidconnect::core::{CoreAuthenticationFlow, CoreClient, CoreProviderMetadata};
use openidconnect::{
    AuthorizationCode, ClientId, ClientSecret, CsrfToken, IssuerUrl, Nonce, PkceCodeChallenge, PkceCodeVerifier,
    RedirectUrl, Scope, TokenResponse,
};

use crate::config::{Config, OidcProviderConfig};
use crate::error::{AppError, AppResult};
use crate::services::oidc::OidcRuntime;

const DISCOVERY_LIFETIME: Duration = Duration::from_secs(60 * 60);

pub struct AuthorizationStart {
    pub authorize_url: String,
    pub state: String,
    pub pkce_verifier: String,
    pub nonce: String,
}

pub struct VerifiedIdentity {
    pub subject: String,
    pub email: Option<String>,
    pub email_verified: bool,
    pub name: Option<String>,
}

pub fn find(config: &Config, runtime: &OidcRuntime, provider_id: &str) -> AppResult<OidcProviderConfig> {
    super::find_provider(config, runtime, provider_id).ok_or(AppError::NotFound)
}

pub fn callback_url(config: &Config, provider_id: &str) -> AppResult<String> {
    let public_url = config
        .public_url
        .as_deref()
        .ok_or_else(|| AppError::Internal(anyhow!("public_url is required for OIDC")))?;
    Ok(format!(
        "{}/api/v1/auth/oidc/{provider_id}/callback",
        public_url.trim_end_matches('/')
    ))
}

fn provider_unavailable(provider: &OidcProviderConfig) -> AppError {
    AppError::Validation(format!("{} is not reachable right now, try again later", provider.display_name))
}

async fn metadata(runtime: &OidcRuntime, provider: &OidcProviderConfig) -> AppResult<CoreProviderMetadata> {
    {
        let discovered = runtime.discovered.lock().expect("oidc discovery lock poisoned");
        if let Some((fetched_at, metadata)) = discovered.get(&provider.id) {
            if fetched_at.elapsed() < DISCOVERY_LIFETIME {
                return Ok(metadata.clone());
            }
        }
    }

    let issuer = IssuerUrl::new(provider.issuer_url.clone())
        .map_err(|error| AppError::Internal(anyhow!("invalid issuer_url for {}: {error}", provider.id)))?;
    let metadata = CoreProviderMetadata::discover_async(issuer, &runtime.http_client)
        .await
        .map_err(|error| {
            tracing::warn!(provider = %provider.id, %error, "OIDC discovery failed");
            provider_unavailable(provider)
        })?;

    runtime
        .discovered
        .lock()
        .expect("oidc discovery lock poisoned")
        .insert(provider.id.clone(), (Instant::now(), metadata.clone()));
    Ok(metadata)
}

fn forget_metadata(runtime: &OidcRuntime, provider: &OidcProviderConfig) {
    runtime
        .discovered
        .lock()
        .expect("oidc discovery lock poisoned")
        .remove(&provider.id);
}

pub async fn start(config: &Config, runtime: &OidcRuntime, provider: &OidcProviderConfig) -> AppResult<AuthorizationStart> {
    let redirect_url = RedirectUrl::new(callback_url(config, &provider.id)?).map_err(anyhow::Error::from)?;
    let client = CoreClient::from_provider_metadata(
        metadata(runtime, provider).await?,
        ClientId::new(provider.client_id.clone()),
        Some(ClientSecret::new(provider.client_secret.clone())),
    )
    .set_redirect_uri(redirect_url);

    let (pkce_challenge, pkce_verifier) = PkceCodeChallenge::new_random_sha256();
    let (authorize_url, state, nonce) = client
        .authorize_url(CoreAuthenticationFlow::AuthorizationCode, CsrfToken::new_random, Nonce::new_random)
        .add_scope(Scope::new("email".to_string()))
        .add_scope(Scope::new("profile".to_string()))
        .set_pkce_challenge(pkce_challenge)
        .url();

    Ok(AuthorizationStart {
        authorize_url: authorize_url.to_string(),
        state: state.secret().clone(),
        pkce_verifier: pkce_verifier.secret().clone(),
        nonce: nonce.secret().clone(),
    })
}

pub async fn finish(
    config: &Config,
    runtime: &OidcRuntime,
    provider: &OidcProviderConfig,
    code: String,
    pkce_verifier: String,
    nonce: String,
) -> AppResult<VerifiedIdentity> {
    let sign_in_failed = || AppError::Validation(format!("Signing in with {} failed, please try again", provider.display_name));

    let redirect_url = RedirectUrl::new(callback_url(config, &provider.id)?).map_err(anyhow::Error::from)?;
    let client = CoreClient::from_provider_metadata(
        metadata(runtime, provider).await?,
        ClientId::new(provider.client_id.clone()),
        Some(ClientSecret::new(provider.client_secret.clone())),
    )
    .set_redirect_uri(redirect_url);

    let token_response = client
        .exchange_code(AuthorizationCode::new(code))
        .map_err(|error| AppError::Internal(anyhow!("provider {} has no token endpoint: {error}", provider.id)))?
        .set_pkce_verifier(PkceCodeVerifier::new(pkce_verifier))
        .request_async(&runtime.http_client)
        .await
        .map_err(|error| {
            tracing::warn!(provider = %provider.id, %error, "OIDC code exchange failed");
            sign_in_failed()
        })?;

    let id_token = token_response.id_token().ok_or_else(|| {
        tracing::warn!(provider = %provider.id, "OIDC token response has no ID token");
        sign_in_failed()
    })?;

    let claims = id_token
        .claims(&client.id_token_verifier(), &Nonce::new(nonce))
        .map_err(|error| {
            tracing::warn!(provider = %provider.id, %error, "OIDC ID token was rejected");
            forget_metadata(runtime, provider);
            sign_in_failed()
        })?;

    Ok(VerifiedIdentity {
        subject: claims.subject().as_str().to_string(),
        email: claims.email().map(|email| email.as_str().to_lowercase()),
        email_verified: claims.email_verified().unwrap_or(false),
        name: claims
            .name()
            .and_then(|name| name.get(None))
            .map(|name| name.as_str().to_string()),
    })
}
