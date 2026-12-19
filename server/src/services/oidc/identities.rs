use std::net::IpAddr;

use serde::Serialize;
use serde_json::json;

use crate::clock::now_unix;
use crate::config::OidcProviderConfig;
use crate::db::identities::{self, NewIdentity};
use crate::db::users;
use crate::error::{AppError, AppResult};
use crate::ids::new_id;
use crate::models::user::User;
use crate::services::audit::{self, ActionRecord, actions, target_kinds};
use crate::services::oidc::provider::VerifiedIdentity;
use crate::services::oidc::{ProviderSummary, find_provider, provider_summaries};
use crate::state::AppState;

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct LinkedIdentityView {
    pub id: String,
    pub provider_id: String,
    pub provider_name: String,
    pub email: Option<String>,
    pub created_at: i64,
    pub last_used_at: Option<i64>,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct IdentityOverview {
    pub providers: Vec<ProviderSummary>,
    pub linked: Vec<LinkedIdentityView>,
}

fn provider_name(state: &AppState, provider_id: &str) -> String {
    find_provider(&state.config, &state.oidc, provider_id)
        .map(|provider| provider.display_name)
        .unwrap_or_else(|| provider_id.to_string())
}

pub async fn overview(state: &AppState, user: &User) -> AppResult<IdentityOverview> {
    let linked = identities::list_for_user(&state.database.reader, &user.id)
        .await?
        .into_iter()
        .map(|record| LinkedIdentityView {
            provider_name: provider_name(state, &record.provider),
            id: record.id,
            provider_id: record.provider,
            email: record.email,
            created_at: record.created_at,
            last_used_at: record.last_used_at,
        })
        .collect();
    Ok(IdentityOverview {
        providers: provider_summaries(&state.config, &state.oidc),
        linked,
    })
}

pub async fn link(
    state: &AppState,
    user_id: &str,
    provider: &OidcProviderConfig,
    identity: VerifiedIdentity,
    client_ip: IpAddr,
) -> AppResult<()> {
    let user = users::find_by_id(&state.database.reader, user_id)
        .await?
        .filter(|user| !user.is_disabled())
        .ok_or(AppError::Unauthorized)?;

    if let Some(existing) = identities::find_by_subject(&state.database.reader, &provider.id, &identity.subject).await? {
        if existing.user_id == user.id {
            return Ok(());
        }
        return Err(AppError::Conflict(format!(
            "This {} account is already linked to someone else",
            provider.display_name
        )));
    }

    let already_linked = identities::list_for_user(&state.database.reader, &user.id)
        .await?
        .iter()
        .any(|record| record.provider == provider.id);
    if already_linked {
        return Err(AppError::Conflict(format!(
            "You already linked a {} account. Unlink it first.",
            provider.display_name
        )));
    }

    identities::insert(
        &state.database.writer,
        &NewIdentity {
            id: &new_id(),
            user_id: &user.id,
            provider: &provider.id,
            subject: &identity.subject,
            email: identity.email.as_deref(),
            created_at: now_unix(),
        },
    )
    .await?;

    audit::record_action(
        &state.database,
        ActionRecord {
            actor_user_id: &user.id,
            action: actions::IDENTITY_LINKED,
            target_kind: target_kinds::USER,
            target_id: &user.id,
            client_ip,
            details: json!({ "provider": provider.id }),
        },
    )
    .await?;
    Ok(())
}

pub async fn unlink(state: &AppState, user: &User, identity_id: &str, client_ip: IpAddr) -> AppResult<()> {
    let linked = identities::list_for_user(&state.database.reader, &user.id).await?;
    let target = linked
        .iter()
        .find(|record| record.id == identity_id)
        .ok_or(AppError::NotFound)?;

    let has_other_way_in = user.password_hash.is_some() || linked.len() > 1;
    if !has_other_way_in {
        return Err(AppError::Validation(
            "Set a password first, or you would have no way to sign in".to_string(),
        ));
    }

    identities::delete_owned(&state.database.writer, &user.id, identity_id).await?;

    audit::record_action(
        &state.database,
        ActionRecord {
            actor_user_id: &user.id,
            action: actions::IDENTITY_UNLINKED,
            target_kind: target_kinds::USER,
            target_id: &user.id,
            client_ip,
            details: json!({ "provider": target.provider }),
        },
    )
    .await?;
    Ok(())
}
