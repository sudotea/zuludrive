use serde::{Deserialize, Serialize};

use crate::auth::password;
use crate::auth::tokens::{generate_token, hash_token};
use crate::clock::now_unix;
use crate::db::shares::{self, NewShare, ShareListRow};
use crate::db::Database;
use crate::error::{AppError, AppResult};
use crate::ids::new_id;
use crate::models::settings::ServerSettings;
use crate::models::user::User;
use crate::services::files::access::{self, Access};
use crate::services::files::encryption;
use crate::services::sharing::link_role::LinkRole;
use crate::services::sharing::link_type::LinkType;
use crate::services::sharing::uploader_name::UploaderNameMode;

const MIN_LINK_PASSWORD_CHARACTERS: usize = 4;
const MAX_DOWNLOAD_LIMIT: i64 = 1_000_000;

#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct CreateLinkRequest {
    pub link_type: LinkType,
    #[serde(default)]
    pub password: Option<String>,
    #[serde(default)]
    pub expires_at: Option<i64>,
    #[serde(default)]
    pub download_limit: Option<i64>,
    #[serde(default)]
    pub uploader_name: UploaderNameMode,
    #[serde(default)]
    pub max_file_bytes: Option<i64>,
    #[serde(default)]
    pub link_role: LinkRole,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct ShareView {
    pub id: String,
    #[schema(value_type = LinkType)]
    pub link_type: String,
    pub has_password: bool,
    pub expires_at: Option<i64>,
    pub download_limit: Option<i64>,
    pub download_count: i64,
    pub created_at: i64,
    pub created_by_name: Option<String>,
    pub is_expired: bool,
    pub uploader_name: UploaderNameMode,
    pub max_file_bytes: Option<i64>,
    pub link_role: LinkRole,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct CreatedLink {
    pub share: ShareView,
    pub token: String,
}

impl ShareView {
    fn from_row(row: ShareListRow, now: i64) -> Self {
        Self {
            is_expired: row.expires_at.is_some_and(|expires_at| expires_at <= now),
            id: row.id,
            link_type: row.link_type,
            has_password: row.has_password,
            expires_at: row.expires_at,
            download_limit: row.download_limit,
            download_count: row.download_count,
            created_at: row.created_at,
            created_by_name: row.created_by_name,
            uploader_name: UploaderNameMode::parse(&row.uploader_name),
            max_file_bytes: row.max_file_bytes,
            link_role: LinkRole::parse(&row.link_role),
        }
    }
}

const SECONDS_PER_DAY: i64 = 86_400;

fn check_policy(request: &CreateLinkRequest, settings: &ServerSettings, now: i64) -> AppResult<()> {
    if !settings.allow_public_links {
        return Err(AppError::Forbidden("Public links are turned off on this server".to_string()));
    }
    let has_password = request.password.as_deref().is_some_and(|password| !password.is_empty());
    if settings.require_link_password && !has_password {
        return Err(AppError::Validation("Links on this server need a password".to_string()));
    }
    if let Some(max_days) = settings.max_link_expiry_days {
        let latest = now + max_days * SECONDS_PER_DAY;
        if request.expires_at.is_none_or(|expires_at| expires_at > latest) {
            return Err(AppError::Validation(format!(
                "Links on this server must expire within {max_days} days"
            )));
        }
    }
    Ok(())
}

fn validate_request(request: &CreateLinkRequest, is_folder: bool, now: i64) -> AppResult<()> {
    if request.link_type.needs_folder() && !is_folder {
        return Err(AppError::Validation(
            "Upload links can only be created for folders".to_string(),
        ));
    }
    if request.link_role != LinkRole::Viewer && (is_folder || request.link_type.allows_upload()) {
        return Err(AppError::Validation(
            "Comment and edit links can only be created for files".to_string(),
        ));
    }
    if let Some(password) = request.password.as_deref().filter(|password| !password.is_empty()) {
        if password.chars().count() < MIN_LINK_PASSWORD_CHARACTERS {
            return Err(AppError::Validation(format!(
                "Link password must be at least {MIN_LINK_PASSWORD_CHARACTERS} characters"
            )));
        }
    }
    if request.expires_at.is_some_and(|expires_at| expires_at <= now) {
        return Err(AppError::Validation("Expiry must be in the future".to_string()));
    }
    if request
        .download_limit
        .is_some_and(|limit| !(1..=MAX_DOWNLOAD_LIMIT).contains(&limit))
    {
        return Err(AppError::Validation("Download limit must be at least 1".to_string()));
    }
    let asks_upload_options = request.uploader_name != UploaderNameMode::Off || request.max_file_bytes.is_some();
    if asks_upload_options && !request.link_type.allows_upload() {
        return Err(AppError::Validation(
            "Uploader name and file size limit only apply to upload links".to_string(),
        ));
    }
    if request.max_file_bytes.is_some_and(|bytes| bytes < 1) {
        return Err(AppError::Validation("File size limit must be above zero".to_string()));
    }
    Ok(())
}

pub async fn create(
    database: &Database,
    settings: &ServerSettings,
    user: &User,
    node_id: &str,
    request: CreateLinkRequest,
) -> AppResult<CreatedLink> {
    let node = access::load_node(database, user, node_id, Access::Edit).await?;
    encryption::ensure_not_encrypted(database, &node.id).await?;
    let now = now_unix();
    validate_request(&request, node.is_folder(), now)?;
    check_policy(&request, settings, now)?;

    let password_hash = match request.password.filter(|password| !password.is_empty()) {
        Some(password) => Some(password::hash_password(password).await?),
        None => None,
    };

    let token = generate_token();
    let token_hash = hash_token(&token);
    let share_id = new_id();

    let new_share = NewShare {
        id: &share_id,
        node_id: &node.id,
        token_hash: &token_hash,
        link_type: request.link_type.as_str(),
        password_hash: password_hash.as_deref(),
        expires_at: request.expires_at,
        download_limit: request.download_limit,
        created_by: &user.id,
        created_at: now,
        uploader_name: request.uploader_name.as_str(),
        max_file_bytes: request.max_file_bytes,
        link_role: request.link_role.as_str(),
    };
    shares::insert(&database.writer, &new_share).await?;

    let share = ShareView {
        id: share_id,
        link_type: request.link_type.as_str().to_string(),
        has_password: password_hash.is_some(),
        expires_at: request.expires_at,
        download_limit: request.download_limit,
        download_count: 0,
        created_at: now,
        created_by_name: Some(user.display_name.clone()),
        is_expired: false,
        uploader_name: request.uploader_name,
        max_file_bytes: request.max_file_bytes,
        link_role: request.link_role,
    };

    Ok(CreatedLink { share, token })
}

pub async fn list(database: &Database, user: &User, node_id: &str) -> AppResult<Vec<ShareView>> {
    let node = access::load_node(database, user, node_id, Access::Edit).await?;
    let now = now_unix();
    let rows = shares::list_for_node(&database.reader, &node.id).await?;
    Ok(rows.into_iter().map(|row| ShareView::from_row(row, now)).collect())
}

pub async fn revoke(database: &Database, user: &User, share_id: &str) -> AppResult<String> {
    let share = shares::find_by_id(&database.reader, share_id)
        .await?
        .filter(|share| share.revoked_at.is_none())
        .ok_or(AppError::NotFound)?;

    access::load_node_in_any_state(database, user, &share.node_id, Access::Edit).await?;
    shares::revoke(&database.writer, &share.id, now_unix()).await?;
    Ok(share.node_id)
}

const ACCESS_LOG_LIMIT: i64 = 100;

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct AccessLogView {
    pub action: String,
    pub node_name: Option<String>,
    pub client_ip: Option<String>,
    pub user_agent: Option<String>,
    pub uploader_name: Option<String>,
    pub created_at: i64,
}

pub async fn access_log(database: &Database, user: &User, share_id: &str) -> AppResult<Vec<AccessLogView>> {
    let share = shares::find_by_id(&database.reader, share_id)
        .await?
        .ok_or(AppError::NotFound)?;
    access::load_node_in_any_state(database, user, &share.node_id, Access::Edit).await?;

    let rows = shares::list_access_log(&database.reader, &share.id, ACCESS_LOG_LIMIT).await?;
    Ok(rows
        .into_iter()
        .map(|row| AccessLogView {
            action: row.action,
            node_name: row.node_name,
            client_ip: row.client_ip,
            user_agent: row.user_agent,
            uploader_name: row.uploader_name,
            created_at: row.created_at,
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn request(link_type: LinkType) -> CreateLinkRequest {
        CreateLinkRequest {
            link_type,
            password: None,
            expires_at: None,
            download_limit: None,
            uploader_name: UploaderNameMode::Off,
            max_file_bytes: None,
            link_role: LinkRole::Viewer,
        }
    }

    #[test]
    fn upload_links_need_folders() {
        assert!(validate_request(&request(LinkType::UploadOnly), false, 100).is_err());
        assert!(validate_request(&request(LinkType::UploadOnly), true, 100).is_ok());
        assert!(validate_request(&request(LinkType::Download), false, 100).is_ok());
    }

    #[test]
    fn comment_and_edit_links_need_files() {
        let mut editor_link = request(LinkType::Download);
        editor_link.link_role = LinkRole::Editor;
        assert!(validate_request(&editor_link, false, 100).is_ok());
        assert!(validate_request(&editor_link, true, 100).is_err());

        let mut commenter_upload = request(LinkType::UploadOnly);
        commenter_upload.link_role = LinkRole::Commenter;
        assert!(validate_request(&commenter_upload, true, 100).is_err());
    }

    #[test]
    fn expiry_and_limits_are_checked() {
        let mut expired = request(LinkType::Download);
        expired.expires_at = Some(50);
        assert!(validate_request(&expired, false, 100).is_err());

        let mut zero_limit = request(LinkType::Download);
        zero_limit.download_limit = Some(0);
        assert!(validate_request(&zero_limit, false, 100).is_err());

        let mut short_password = request(LinkType::Download);
        short_password.password = Some("abc".to_string());
        assert!(validate_request(&short_password, false, 100).is_err());
    }

    #[test]
    fn upload_options_need_upload_links() {
        let mut download_with_name = request(LinkType::Download);
        download_with_name.uploader_name = UploaderNameMode::Required;
        assert!(validate_request(&download_with_name, true, 100).is_err());

        let mut request_with_options = request(LinkType::UploadOnly);
        request_with_options.uploader_name = UploaderNameMode::Required;
        request_with_options.max_file_bytes = Some(10 * 1024 * 1024);
        assert!(validate_request(&request_with_options, true, 100).is_ok());

        request_with_options.max_file_bytes = Some(0);
        assert!(validate_request(&request_with_options, true, 100).is_err());
    }
}
