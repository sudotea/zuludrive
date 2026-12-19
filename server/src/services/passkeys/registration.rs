use std::net::IpAddr;

use anyhow::anyhow;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use webauthn_rs::prelude::{CredentialID, RegisterPublicKeyCredential, Uuid};

use crate::auth::passkey_ceremonies::PendingRegistration;
use crate::clock::now_unix;
use crate::db::passkeys::{self, NewPasskey};
use crate::error::{AppError, AppResult};
use crate::ids::new_id;
use crate::models::user::User;
use crate::services::audit::actions;
use crate::services::passkeys::{
    PasskeyChallenge, PasskeySummary, ceremony_expired, credential_id_of, parse_stored, record_audit, relying_party, to_options,
};
use crate::services::two_factor::recovery_codes;
use crate::state::AppState;

const MAX_PASSKEYS_PER_USER: usize = 20;
pub const MAX_NAME_CHARACTERS: usize = 64;

#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct FinishRegistration {
    pub ceremony_token: String,
    pub name: String,
    #[schema(value_type = Object)]
    pub credential: RegisterPublicKeyCredential,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct RegisteredPasskey {
    pub passkey: PasskeySummary,
    pub recovery_codes: Option<Vec<String>>,
}

pub fn clean_name(name: &str) -> AppResult<String> {
    let trimmed = name.trim();
    if trimmed.is_empty() || trimmed.chars().count() > MAX_NAME_CHARACTERS {
        return Err(AppError::Validation(format!(
            "Passkey names must be 1 to {MAX_NAME_CHARACTERS} characters"
        )));
    }
    Ok(trimmed.to_string())
}

fn require_discoverable_credential(options: &mut Value) {
    let Some(public_key) = options.get_mut("publicKey").and_then(Value::as_object_mut) else {
        return;
    };
    let selection = public_key
        .entry("authenticatorSelection")
        .or_insert_with(|| json!({ "userVerification": "required" }));
    if let Some(selection) = selection.as_object_mut() {
        selection.insert("residentKey".to_string(), json!("required"));
        selection.insert("requireResidentKey".to_string(), json!(true));
    }
}

pub async fn begin(state: &AppState, user: &User) -> AppResult<PasskeyChallenge> {
    let relying_party = relying_party(state)?;
    let existing = passkeys::list_for_user(&state.database.reader, &user.id).await?;
    if existing.len() >= MAX_PASSKEYS_PER_USER {
        return Err(AppError::Validation(format!(
            "You can have at most {MAX_PASSKEYS_PER_USER} passkeys"
        )));
    }

    let mut exclude_credentials: Vec<CredentialID> = Vec::with_capacity(existing.len());
    for stored in &existing {
        exclude_credentials.push(parse_stored(stored)?.cred_id().clone());
    }
    let user_handle = Uuid::parse_str(&user.id).map_err(|error| AppError::Internal(anyhow!("user id is not a UUID: {error}")))?;
    let display_name = if user.display_name.trim().is_empty() {
        user.email.as_str()
    } else {
        user.display_name.as_str()
    };

    let (challenge, registration) = relying_party
        .start_passkey_registration(user_handle, &user.email, display_name, Some(exclude_credentials))
        .map_err(|error| AppError::Internal(anyhow!("could not start passkey setup: {error}")))?;

    let mut options = to_options(&challenge)?;
    require_discoverable_credential(&mut options);
    let ceremony_token = state.passkey_ceremonies.registrations.start(PendingRegistration {
        user_id: user.id.clone(),
        registration,
    });
    Ok(PasskeyChallenge { ceremony_token, options })
}

pub async fn finish(
    state: &AppState,
    user: &User,
    request: FinishRegistration,
    client_ip: IpAddr,
) -> AppResult<RegisteredPasskey> {
    let name = clean_name(&request.name)?;
    let pending = state
        .passkey_ceremonies
        .registrations
        .take(&request.ceremony_token)
        .filter(|pending| pending.user_id == user.id)
        .ok_or_else(ceremony_expired)?;

    let passkey = relying_party(state)?
        .finish_passkey_registration(&request.credential, &pending.registration)
        .map_err(|error| {
            tracing::debug!(%error, "passkey registration was rejected");
            AppError::Validation("The passkey could not be verified, please try again".to_string())
        })?;

    let credential_id = credential_id_of(&passkey);
    if passkeys::find_by_credential(&state.database.reader, &credential_id).await?.is_some() {
        return Err(AppError::Conflict("This passkey is already added".to_string()));
    }

    let passkey_json = serde_json::to_string(&passkey)
        .map_err(|error| AppError::Internal(anyhow!("could not save the passkey: {error}")))?;
    let new_codes = (!user.has_two_factor()).then(recovery_codes::generate);
    let passkey_id = new_id();
    let now = now_unix();
    passkeys::insert(
        &state.database.writer,
        &NewPasskey {
            id: &passkey_id,
            user_id: &user.id,
            name: &name,
            credential_id: &credential_id,
            passkey_json: &passkey_json,
        },
        new_codes.as_ref().map(|codes| codes.stored.as_slice()),
        now,
    )
    .await?;
    record_audit(state, &user.id, actions::PASSKEY_ADDED, client_ip, &name).await?;

    Ok(RegisteredPasskey {
        passkey: PasskeySummary {
            id: passkey_id,
            name,
            created_at: now,
            last_used_at: None,
        },
        recovery_codes: new_codes.map(|codes| codes.plain),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_trimmed_and_limited() {
        assert_eq!(clean_name("  Laptop  ").unwrap(), "Laptop");
        assert!(clean_name("   ").is_err());
        assert!(clean_name(&"a".repeat(MAX_NAME_CHARACTERS + 1)).is_err());
    }

    #[test]
    fn registration_asks_for_a_discoverable_credential() {
        let mut options = json!({ "publicKey": { "authenticatorSelection": { "residentKey": "discouraged", "requireResidentKey": false } } });
        require_discoverable_credential(&mut options);
        assert_eq!(options["publicKey"]["authenticatorSelection"]["residentKey"], "required");
        assert_eq!(options["publicKey"]["authenticatorSelection"]["requireResidentKey"], true);

        let mut without_selection = json!({ "publicKey": {} });
        require_discoverable_credential(&mut without_selection);
        assert_eq!(without_selection["publicKey"]["authenticatorSelection"]["userVerification"], "required");
    }
}
