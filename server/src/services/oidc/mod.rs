pub mod identities;
pub mod managed;
pub mod provider;
pub mod sign_in;

use std::collections::HashMap;
use std::sync::{Mutex, RwLock};
use std::time::Instant;

use anyhow::{Context, bail};
use openidconnect::core::CoreProviderMetadata;
use openidconnect::reqwest;
use serde::Serialize;

use crate::auth::oidc_flow::PendingFlows;
use crate::config::{Config, OidcProviderConfig};

pub struct OidcRuntime {
    pub http_client: reqwest::Client,
    pub pending_flows: PendingFlows,
    discovered: Mutex<HashMap<String, (Instant, CoreProviderMetadata)>>,
    managed_providers: RwLock<Vec<OidcProviderConfig>>,
}

impl OidcRuntime {
    pub fn new() -> anyhow::Result<Self> {
        let http_client = reqwest::ClientBuilder::new()
            .redirect(reqwest::redirect::Policy::none())
            .timeout(std::time::Duration::from_secs(15))
            .build()
            .context("failed to create the OIDC HTTP client")?;
        Ok(Self {
            http_client,
            pending_flows: PendingFlows::default(),
            discovered: Mutex::new(HashMap::new()),
            managed_providers: RwLock::new(Vec::new()),
        })
    }

    pub fn replace_managed_providers(&self, providers: Vec<OidcProviderConfig>) {
        self.discovered.lock().expect("oidc discovery lock poisoned").clear();
        *self.managed_providers.write().expect("oidc providers lock poisoned") = providers;
    }

    fn managed_providers(&self) -> Vec<OidcProviderConfig> {
        self.managed_providers.read().expect("oidc providers lock poisoned").clone()
    }
}

pub fn all_providers(config: &Config, runtime: &OidcRuntime) -> Vec<OidcProviderConfig> {
    let mut providers = config.oidc_providers.clone();
    providers.extend(
        runtime
            .managed_providers()
            .into_iter()
            .filter(|managed| !config.oidc_providers.iter().any(|from_file| from_file.id == managed.id)),
    );
    providers
}

pub fn find_provider(config: &Config, runtime: &OidcRuntime, provider_id: &str) -> Option<OidcProviderConfig> {
    all_providers(config, runtime)
        .into_iter()
        .find(|provider| provider.id == provider_id)
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct ProviderSummary {
    pub id: String,
    pub display_name: String,
}

pub fn provider_summaries(config: &Config, runtime: &OidcRuntime) -> Vec<ProviderSummary> {
    all_providers(config, runtime)
        .into_iter()
        .map(|provider| ProviderSummary {
            id: provider.id,
            display_name: provider.display_name,
        })
        .collect()
}

pub fn is_valid_provider_id(provider_id: &str) -> bool {
    !provider_id.is_empty()
        && provider_id.len() <= 40
        && provider_id
            .chars()
            .all(|character| character.is_ascii_lowercase() || character.is_ascii_digit() || character == '-')
}

pub fn validate_config(config: &Config) -> anyhow::Result<()> {
    if config.oidc_providers.is_empty() {
        return Ok(());
    }
    if config.public_url.is_none() {
        bail!("public_url must be set when oidc_providers are configured");
    }

    let mut seen_ids = Vec::new();
    for provider in &config.oidc_providers {
        if !is_valid_provider_id(&provider.id) {
            bail!("OIDC provider id {:?} may only use lowercase letters, digits and dashes", provider.id);
        }
        if seen_ids.contains(&provider.id) {
            bail!("OIDC provider id {:?} is used twice", provider.id);
        }
        if provider.display_name.trim().is_empty() || provider.client_id.is_empty() {
            bail!("OIDC provider {:?} needs a display_name and client_id", provider.id);
        }
        seen_ids.push(provider.id.clone());
    }
    Ok(())
}
