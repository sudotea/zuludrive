pub mod discovery;
pub mod endpoints;
pub mod locks;
pub mod token;

use serde::{Deserialize, Serialize};

use crate::clock::now_unix;
use crate::error::{AppError, AppResult};
use crate::models::user::User;
use crate::services::files::access::{self, Access};
use crate::services::files::locks as password_locks;
use crate::state::AppState;
use token::AccessGrant;

pub const WOPI_FILES_PATH: &str = "/wopi/files";
const MILLISECONDS_PER_SECOND: i64 = 1000;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum OfficeMode {
    #[default]
    Edit,
    Suggest,
    View,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct OfficeSession {
    pub editor_url: String,
    pub access_token: String,
    pub access_token_ttl: i64,
    pub can_edit: bool,
    pub mode: OfficeMode,
    pub file_name: String,
}

pub fn server_url(state: &AppState) -> Option<String> {
    let settings = state.settings();
    if !settings.office_editing_enabled {
        return None;
    }
    settings
        .office_server_url
        .filter(|address| !address.trim().is_empty())
        .or_else(|| state.config.office.server_url.clone())
}

pub fn is_available(state: &AppState) -> bool {
    server_url(state).is_some() && state.config.public_url.is_some()
}

pub fn office_origin(state: &AppState) -> Option<String> {
    let parsed = url::Url::parse(&server_url(state)?).ok()?;
    Some(parsed.origin().ascii_serialization())
}

fn extension_of(file_name: &str) -> Option<&str> {
    file_name.rsplit_once('.').map(|(_, extension)| extension).filter(|extension| !extension.is_empty())
}

pub async fn start_session(state: &AppState, user: &User, file_id: &str, requested_mode: OfficeMode) -> AppResult<OfficeSession> {
    let (Some(server_url), Some(public_url)) = (server_url(state), state.config.public_url.as_deref()) else {
        return Err(AppError::NotFound);
    };
    let node = access::load_node(&state.database, user, file_id, Access::View).await?;
    password_locks::ensure_unlocked(&state.database, user, &node.id).await?;
    if !node.is_file() {
        return Err(AppError::Validation("Only files can be opened in the office editor".to_string()));
    }
    let wants_changes = requested_mode != OfficeMode::View;
    let may_edit = wants_changes && access::has_access(&state.database, user, &node, Access::Edit).await?;
    let may_suggest =
        wants_changes && !may_edit && access::has_access(&state.database, user, &node, Access::Comment).await?;

    let actions = discovery::actions(&server_url).await.map_err(|error| {
        tracing::warn!(error = format!("{error:#}"), "could not read the office server discovery");
        AppError::Validation("The office server could not be reached".to_string())
    })?;
    let extension = extension_of(&node.name).unwrap_or_default();
    let action = discovery::pick(&actions, extension, may_edit || may_suggest)
        .ok_or_else(|| AppError::Validation("This kind of file cannot be opened in the office editor".to_string()))?;
    let can_edit = (may_edit || may_suggest) && action.name == "edit";
    let suggest_only = may_suggest && can_edit;
    let mode = match (requested_mode, can_edit) {
        (_, false) => OfficeMode::View,
        _ if suggest_only => OfficeMode::Suggest,
        (OfficeMode::Suggest, true) => OfficeMode::Suggest,
        _ => OfficeMode::Edit,
    };

    let wopi_source = format!("{}{WOPI_FILES_PATH}/{}", public_url.trim_end_matches('/'), node.id);
    let grant = AccessGrant {
        file_id: node.id.clone(),
        user_id: user.id.clone(),
        can_write: can_edit,
        suggest_only,
        expires_at: now_unix() + token::TOKEN_LIFETIME_SECONDS,
    };
    Ok(OfficeSession {
        editor_url: discovery::editor_url(action, &wopi_source),
        access_token: token::issue(&state.secret_key, &grant),
        access_token_ttl: grant.expires_at * MILLISECONDS_PER_SECOND,
        can_edit,
        mode,
        file_name: node.name,
    })
}
