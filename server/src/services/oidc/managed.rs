use anyhow::Context;
use serde::{Deserialize, Serialize};

use crate::clock::now_unix;
use crate::config::OidcProviderConfig;
use crate::db::oidc_providers::{self, OidcProviderRow, ProviderFields};
use crate::error::{AppError, AppResult};
use crate::services::oidc::{is_valid_provider_id, provider};
use crate::state::AppState;

const SECRET_CONTEXT: &str = "oidc.client_secret";
const MAX_DISPLAY_NAME_CHARACTERS: usize = 60;
const MAX_FIELD_CHARACTERS: usize = 512;

#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum ProviderSource {
    ConfigFile,
    AdminPanel,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct ProviderView {
    pub id: String,
    pub display_name: String,
    pub issuer_url: String,
    pub client_id: String,
    pub has_secret: bool,
    pub auto_create_accounts: bool,
    pub enabled: bool,
    pub source: ProviderSource,
    pub callback_url: Option<String>,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct ProviderList {
    pub providers: Vec<ProviderView>,
    pub public_url_set: bool,
}

#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct ProviderInput {
    #[serde(default)]
    pub id: String,
    pub display_name: String,
    pub issuer_url: String,
    pub client_id: String,
    #[serde(default)]
    pub client_secret: Option<String>,
    #[serde(default)]
    pub auto_create_accounts: bool,
    #[serde(default = "enabled_by_default")]
    pub enabled: bool,
}

fn enabled_by_default() -> bool {
    true
}

struct CleanedInput {
    display_name: String,
    issuer_url: String,
    client_id: String,
    client_secret: Option<String>,
}

fn clean(input: &ProviderInput) -> AppResult<CleanedInput> {
    let display_name = input.display_name.trim().to_string();
    let issuer_url = input.issuer_url.trim().trim_end_matches('/').to_string();
    let client_id = input.client_id.trim().to_string();
    let client_secret = input
        .client_secret
        .as_deref()
        .map(str::trim)
        .filter(|secret| !secret.is_empty())
        .map(str::to_string);

    if display_name.is_empty() || display_name.chars().count() > MAX_DISPLAY_NAME_CHARACTERS {
        return Err(AppError::Validation(format!(
            "Button label must be between 1 and {MAX_DISPLAY_NAME_CHARACTERS} characters"
        )));
    }
    if client_id.is_empty() {
        return Err(AppError::Validation("Client ID is required".to_string()));
    }
    let too_long = [&issuer_url, &client_id]
        .iter()
        .any(|value| value.chars().count() > MAX_FIELD_CHARACTERS)
        || client_secret.as_ref().is_some_and(|secret| secret.chars().count() > MAX_FIELD_CHARACTERS);
    if too_long {
        return Err(AppError::Validation("One of the values is too long".to_string()));
    }
    let is_local_test_issuer = issuer_url.starts_with("http://localhost") || issuer_url.starts_with("http://127.0.0.1");
    if !issuer_url.starts_with("https://") && !is_local_test_issuer {
        return Err(AppError::Validation("Issuer URL must start with https://".to_string()));
    }
    Ok(CleanedInput {
        display_name,
        issuer_url,
        client_id,
        client_secret,
    })
}

fn require_public_url(state: &AppState) -> AppResult<()> {
    if state.config.public_url.is_none() {
        return Err(AppError::Validation(
            "Set public_url in the server config before adding sign-in providers".to_string(),
        ));
    }
    Ok(())
}

fn is_from_config_file(state: &AppState, provider_id: &str) -> bool {
    state.config.oidc_providers.iter().any(|provider| provider.id == provider_id)
}

fn decrypt_secret(state: &AppState, row: &OidcProviderRow) -> anyhow::Result<String> {
    let bytes = state
        .secret_key
        .decrypt(&row.client_secret_encrypted, SECRET_CONTEXT)
        .with_context(|| format!("failed to read the client secret of sign-in provider {}", row.id))?;
    String::from_utf8(bytes).context("client secret is not valid text")
}

pub async fn reload(state: &AppState) -> anyhow::Result<()> {
    let rows = oidc_providers::list(&state.database.reader).await?;
    let mut providers = Vec::new();
    for row in rows.into_iter().filter(|row| row.enabled) {
        match decrypt_secret(state, &row) {
            Ok(client_secret) => providers.push(OidcProviderConfig {
                id: row.id,
                display_name: row.display_name,
                issuer_url: row.issuer_url,
                client_id: row.client_id,
                client_secret,
                auto_create_accounts: row.auto_create_accounts,
            }),
            Err(error) => tracing::warn!(error = format!("{error:#}"), "skipping a sign-in provider"),
        }
    }
    state.oidc.replace_managed_providers(providers);
    Ok(())
}

fn callback_url(state: &AppState, provider_id: &str) -> Option<String> {
    provider::callback_url(&state.config, provider_id).ok()
}

pub async fn list(state: &AppState) -> AppResult<ProviderList> {
    let mut providers: Vec<ProviderView> = state
        .config
        .oidc_providers
        .iter()
        .map(|provider| ProviderView {
            id: provider.id.clone(),
            display_name: provider.display_name.clone(),
            issuer_url: provider.issuer_url.clone(),
            client_id: provider.client_id.clone(),
            has_secret: !provider.client_secret.is_empty(),
            auto_create_accounts: provider.auto_create_accounts,
            enabled: true,
            source: ProviderSource::ConfigFile,
            callback_url: callback_url(state, &provider.id),
        })
        .collect();

    for row in oidc_providers::list(&state.database.reader).await? {
        if is_from_config_file(state, &row.id) {
            continue;
        }
        providers.push(ProviderView {
            callback_url: callback_url(state, &row.id),
            has_secret: !row.client_secret_encrypted.is_empty(),
            id: row.id,
            display_name: row.display_name,
            issuer_url: row.issuer_url,
            client_id: row.client_id,
            auto_create_accounts: row.auto_create_accounts,
            enabled: row.enabled,
            source: ProviderSource::AdminPanel,
        });
    }

    Ok(ProviderList {
        providers,
        public_url_set: state.config.public_url.is_some(),
    })
}

pub async fn create(state: &AppState, input: &ProviderInput) -> AppResult<()> {
    require_public_url(state)?;
    let provider_id = input.id.trim().to_lowercase();
    if !is_valid_provider_id(&provider_id) {
        return Err(AppError::Validation(
            "ID may only use lowercase letters, digits and dashes (up to 40)".to_string(),
        ));
    }
    let already_used = is_from_config_file(state, &provider_id)
        || oidc_providers::find(&state.database.reader, &provider_id).await?.is_some();
    if already_used {
        return Err(AppError::Conflict("A sign-in provider with this ID already exists".to_string()));
    }

    let cleaned = clean(input)?;
    let client_secret = cleaned
        .client_secret
        .ok_or_else(|| AppError::Validation("Client secret is required".to_string()))?;
    let encrypted = state.secret_key.encrypt(client_secret.as_bytes(), SECRET_CONTEXT)?;
    let fields = ProviderFields {
        display_name: &cleaned.display_name,
        issuer_url: &cleaned.issuer_url,
        client_id: &cleaned.client_id,
        client_secret_encrypted: &encrypted,
        auto_create_accounts: input.auto_create_accounts,
        enabled: input.enabled,
    };
    oidc_providers::insert(&state.database.writer, &provider_id, &fields, now_unix()).await?;
    reload(state).await?;
    Ok(())
}

pub async fn update(state: &AppState, provider_id: &str, input: &ProviderInput) -> AppResult<()> {
    if is_from_config_file(state, provider_id) {
        return Err(AppError::Validation(
            "This provider is set in the config file. Change it there.".to_string(),
        ));
    }
    let existing = oidc_providers::find(&state.database.reader, provider_id)
        .await?
        .ok_or(AppError::NotFound)?;
    let cleaned = clean(input)?;
    let encrypted = match cleaned.client_secret {
        Some(secret) => state.secret_key.encrypt(secret.as_bytes(), SECRET_CONTEXT)?,
        None => existing.client_secret_encrypted,
    };
    let fields = ProviderFields {
        display_name: &cleaned.display_name,
        issuer_url: &cleaned.issuer_url,
        client_id: &cleaned.client_id,
        client_secret_encrypted: &encrypted,
        auto_create_accounts: input.auto_create_accounts,
        enabled: input.enabled,
    };
    oidc_providers::update(&state.database.writer, provider_id, &fields, now_unix()).await?;
    reload(state).await?;
    Ok(())
}

pub async fn delete(state: &AppState, provider_id: &str) -> AppResult<()> {
    if is_from_config_file(state, provider_id) {
        return Err(AppError::Validation(
            "This provider is set in the config file. Remove it there.".to_string(),
        ));
    }
    let relying = oidc_providers::count_users_relying_on(&state.database.reader, provider_id).await?;
    if relying > 0 {
        return Err(AppError::Conflict(format!(
            "{relying} {} can only sign in with this provider. Turn it off instead, or give them a password first.",
            if relying == 1 { "person" } else { "people" }
        )));
    }
    let removed = oidc_providers::delete(&state.database.writer, provider_id).await?;
    if removed == 0 {
        return Err(AppError::NotFound);
    }
    reload(state).await?;
    Ok(())
}
