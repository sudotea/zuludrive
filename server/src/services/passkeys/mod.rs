pub mod manage;
pub mod registration;
pub mod sign_in;

use std::net::IpAddr;

use anyhow::anyhow;
use data_encoding::BASE64URL_NOPAD;
use serde::Serialize;
use serde_json::json;
use webauthn_rs::prelude::{Passkey, Url, Webauthn, WebauthnBuilder};

use crate::db::passkeys::StoredPasskey;
use crate::error::{AppError, AppResult};
use crate::services::audit::{self, ActionRecord, target_kinds};
use crate::state::AppState;

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct PasskeySummary {
    pub id: String,
    pub name: String,
    pub created_at: i64,
    pub last_used_at: Option<i64>,
}

impl From<&StoredPasskey> for PasskeySummary {
    fn from(stored: &StoredPasskey) -> Self {
        Self {
            id: stored.id.clone(),
            name: stored.name.clone(),
            created_at: stored.created_at,
            last_used_at: stored.last_used_at,
        }
    }
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct PasskeyChallenge {
    pub ceremony_token: String,
    pub options: serde_json::Value,
}

pub fn is_available(state: &AppState) -> bool {
    relying_party(state).is_ok()
}

pub fn relying_party(state: &AppState) -> AppResult<Webauthn> {
    let public_url = state
        .config
        .public_url
        .as_deref()
        .ok_or_else(|| AppError::Forbidden("Passkeys need the server's public address (public_url) to be set".to_string()))?;
    let parsed = Url::parse(public_url).map_err(|error| AppError::Internal(anyhow!("public_url is not a valid address: {error}")))?;
    let origin = Url::parse(&parsed.origin().ascii_serialization())
        .map_err(|error| AppError::Internal(anyhow!("public_url has no usable origin: {error}")))?;
    let domain = match origin.host() {
        Some(url::Host::Domain(domain)) => domain.to_string(),
        _ => {
            return Err(AppError::Forbidden(
                "Passkeys need public_url to use a domain name, not an IP address".to_string(),
            ));
        }
    };
    let site_name = state.settings().site_name;

    WebauthnBuilder::new(&domain, &origin)
        .and_then(|builder| builder.rp_name(&site_name).build())
        .map_err(|error| AppError::Internal(anyhow!("could not set up passkeys: {error}")))
}

pub fn encode_credential_id(bytes: &[u8]) -> String {
    BASE64URL_NOPAD.encode(bytes)
}

pub fn credential_id_of(passkey: &Passkey) -> String {
    let bytes: &[u8] = passkey.cred_id().as_ref();
    encode_credential_id(bytes)
}

pub fn parse_stored(stored: &StoredPasskey) -> AppResult<Passkey> {
    serde_json::from_str(&stored.passkey_json)
        .map_err(|error| AppError::Internal(anyhow!("stored passkey {} could not be read: {error}", stored.id)))
}

pub fn to_options<T: Serialize>(challenge: &T) -> AppResult<serde_json::Value> {
    serde_json::to_value(challenge).map_err(|error| AppError::Internal(anyhow!("could not prepare the passkey request: {error}")))
}

pub fn ceremony_expired() -> AppError {
    AppError::Validation("This passkey request has expired, please try again".to_string())
}

pub async fn record_audit(
    state: &AppState,
    user_id: &str,
    action: &str,
    client_ip: IpAddr,
    passkey_name: &str,
) -> AppResult<()> {
    audit::record_action(
        &state.database,
        ActionRecord {
            actor_user_id: user_id,
            action,
            target_kind: target_kinds::USER,
            target_id: user_id,
            client_ip,
            details: json!({ "passkey": passkey_name }),
        },
    )
    .await?;
    Ok(())
}
