use std::net::IpAddr;
use std::time::Duration;

use axum_extra::extract::cookie::{Cookie, CookieJar, SameSite};
use serde::Serialize;

use crate::auth::password;
use crate::auth::tokens::{hash_token, tokens_match};
use crate::clock::now_unix;
use crate::db::shares::{self, AccessLogEntry, ShareRecord};
use crate::db::{Database, locks, nodes, users, versions};
use crate::error::{AppError, AppResult};
use crate::ids::is_valid_id;
use crate::models::node::{Breadcrumb, Node, NodeView, Owner};
use crate::models::version::FileVersion;
use crate::services::files::access::FolderLocation;
use crate::services::sharing::link_role::LinkRole;
use crate::services::sharing::link_type::{LinkPermissions, LinkType};
use crate::services::sharing::uploader_name::UploaderNameMode;
use crate::state::AppState;

const UNLOCK_COOKIE_PREFIX: &str = "zuludrive_share_";
const UNLOCK_COOKIE_HOURS: i64 = 24;
const FAILED_PASSWORD_DELAY: Duration = Duration::from_millis(500);
const MAX_SHARED_FOLDER_ITEMS: i64 = 5000;
const ROOT_REFERENCE: &str = "root";

pub mod actions {
    pub const OPENED: &str = "opened";
    pub const UNLOCK_FAILED: &str = "unlock_failed";
    pub const DOWNLOADED: &str = "downloaded";
    pub const ARCHIVE_DOWNLOADED: &str = "archive_downloaded";
    pub const UPLOADED: &str = "uploaded";
    pub const COMMENTED: &str = "commented";
}

pub struct SharedAccess {
    pub share: ShareRecord,
    pub link_type: LinkType,
    pub link_role: LinkRole,
    pub root: Node,
}

pub struct Visitor<'a> {
    pub client_ip: IpAddr,
    pub user_agent: Option<&'a str>,
    pub uploader_name: Option<&'a str>,
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct ShareInfo {
    pub permissions: LinkPermissions,
    pub expires_at: Option<i64>,
    pub root: NodeView,
    pub shared_by: Option<String>,
    pub uploader_name: UploaderNameMode,
    pub max_file_bytes: Option<i64>,
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct SharedFolder {
    pub folder: NodeView,
    pub path: Vec<Breadcrumb>,
    pub items: Vec<NodeView>,
}

fn unlock_cookie_name(share_id: &str) -> String {
    format!("{UNLOCK_COOKIE_PREFIX}{share_id}")
}

fn unlock_value(share: &ShareRecord) -> Option<String> {
    share
        .password_hash
        .as_ref()
        .map(|password_hash| hash_token(&format!("{}:{}", share.token_hash, password_hash)))
}

async fn find_share(state: &AppState, token: &str, client_ip: IpAddr) -> AppResult<ShareRecord> {
    let ip_key = client_ip.to_string();
    state.share_limits.lookups_by_ip.check(&ip_key)?;

    let share = shares::find_active_by_token_hash(&state.database.reader, &hash_token(token)).await?;
    let Some(share) = share else {
        state.share_limits.lookups_by_ip.record_failure(&ip_key);
        return Err(AppError::NotFound);
    };

    if share.expires_at.is_some_and(|expires_at| expires_at <= now_unix()) {
        return Err(AppError::LinkExpired);
    }

    Ok(share)
}

async fn load_root(database: &Database, share: &ShareRecord) -> AppResult<Node> {
    let chain = nodes::ancestor_chain(&database.reader, &share.node_id).await?;
    let root = chain.last().cloned().ok_or(AppError::NotFound)?;

    if chain.iter().any(Node::is_trashed) {
        return Err(AppError::NotFound);
    }

    if let Owner::User(owner_id) = root.owner() {
        let owner = users::find_by_id(&database.reader, &owner_id).await?;
        if owner.is_none_or(|owner| owner.is_disabled()) {
            return Err(AppError::NotFound);
        }
    }

    Ok(root)
}

pub async fn resolve(
    state: &AppState,
    token: &str,
    cookies: &CookieJar,
    client_ip: IpAddr,
) -> AppResult<SharedAccess> {
    let share = find_share(state, token, client_ip).await?;
    let link_type = LinkType::parse(&share.link_type).ok_or(AppError::NotFound)?;

    if let Some(expected) = unlock_value(&share) {
        let provided = cookies.get(&unlock_cookie_name(&share.id)).map(|cookie| cookie.value());
        if !provided.is_some_and(|value| tokens_match(value, &expected)) {
            return Err(AppError::PasswordRequired);
        }
    }

    let root = load_root(&state.database, &share).await?;
    let link_role = LinkRole::parse(&share.link_role);
    Ok(SharedAccess {
        share,
        link_type,
        link_role,
        root,
    })
}

pub async fn unlock(
    state: &AppState,
    token: &str,
    password: String,
    visitor: &Visitor<'_>,
) -> AppResult<Cookie<'static>> {
    let share = find_share(state, token, visitor.client_ip).await?;
    let Some(expected) = unlock_value(&share) else {
        return Err(AppError::Validation("This link does not need a password".to_string()));
    };

    let attempt_key = format!("{}:{}", visitor.client_ip, share.id);
    state.share_limits.passwords.check(&attempt_key)?;

    let password_matches = password::verify_password(password, share.password_hash.clone()).await?;
    if !password_matches {
        state.share_limits.passwords.record_failure(&attempt_key);
        log_access(&state.database, &share, visitor, actions::UNLOCK_FAILED, None).await;
        tokio::time::sleep(FAILED_PASSWORD_DELAY).await;
        return Err(AppError::Forbidden("Wrong password".to_string()));
    }

    state.share_limits.passwords.clear(&attempt_key);
    Ok(Cookie::build((unlock_cookie_name(&share.id), expected))
        .path("/")
        .http_only(true)
        .secure(state.config.uses_secure_cookies())
        .same_site(SameSite::Lax)
        .max_age(time::Duration::hours(UNLOCK_COOKIE_HOURS))
        .build())
}

pub async fn info(database: &Database, access: &SharedAccess) -> AppResult<ShareInfo> {
    let shared_by = users::find_by_id(&database.reader, &access.share.created_by)
        .await?
        .map(|user| user.display_name);

    Ok(ShareInfo {
        permissions: LinkPermissions::new(access.link_type, access.link_role),
        expires_at: access.share.expires_at,
        root: NodeView::from(&access.root),
        shared_by,
        uploader_name: UploaderNameMode::parse(&access.share.uploader_name),
        max_file_bytes: access.share.max_file_bytes,
    })
}

pub async fn find_in_share(database: &Database, access: &SharedAccess, node_id: &str) -> AppResult<Node> {
    let target_id = if node_id == ROOT_REFERENCE { access.root.id.as_str() } else { node_id };
    if is_valid_id(target_id) && !locks::locked_ancestors(&database.reader, target_id).await?.is_empty() {
        return Err(AppError::Locked);
    }
    if node_id == ROOT_REFERENCE || node_id == access.root.id {
        return Ok(access.root.clone());
    }
    if !is_valid_id(node_id) {
        return Err(AppError::NotFound);
    }

    let chain = nodes::ancestor_chain(&database.reader, node_id).await?;
    let root_position = chain
        .iter()
        .position(|ancestor| ancestor.id == access.root.id)
        .ok_or(AppError::NotFound)?;

    if chain[root_position..].iter().any(Node::is_trashed) {
        return Err(AppError::NotFound);
    }

    chain.last().cloned().ok_or(AppError::NotFound)
}

pub async fn folder(database: &Database, access: &SharedAccess, folder_id: &str) -> AppResult<SharedFolder> {
    let folder = find_in_share(database, access, folder_id).await?;
    if !folder.is_folder() {
        return Err(AppError::Validation("This item is not a folder".to_string()));
    }

    let chain = nodes::ancestor_chain(&database.reader, &folder.id).await?;
    let path = chain
        .iter()
        .skip_while(|ancestor| ancestor.id != access.root.id)
        .filter(|ancestor| ancestor.id != folder.id)
        .map(Breadcrumb::from)
        .collect();

    let items = if access.link_type.allows_browsing() {
        let children = nodes::list_children(
            &database.reader,
            &folder.owner(),
            Some(&folder.id),
            None,
            MAX_SHARED_FOLDER_ITEMS,
        )
        .await?;
        children.iter().map(NodeView::from).collect()
    } else {
        Vec::new()
    };

    Ok(SharedFolder {
        folder: NodeView::from(&folder),
        path,
        items,
    })
}

pub async fn file_version(database: &Database, access: &SharedAccess, file_id: &str) -> AppResult<(Node, FileVersion)> {
    if !access.link_type.allows_browsing() {
        return Err(AppError::NotFound);
    }

    let file = find_in_share(database, access, file_id).await?;
    if !file.is_file() {
        return Err(AppError::Validation("Folders are downloaded as an archive".to_string()));
    }

    let version_id = file.current_version_id.clone().ok_or(AppError::NotFound)?;
    let version = versions::find_for_node(&database.reader, &file.id, &version_id)
        .await?
        .ok_or(AppError::NotFound)?;

    Ok((file, version))
}

pub async fn count_download(state: &AppState, access: &SharedAccess, client_ip: IpAddr) -> AppResult<()> {
    let ip_key = client_ip.to_string();
    let hourly_limit = state.settings().share_downloads_per_hour_per_ip;
    if let Some(limit) = hourly_limit {
        state.share_limits.downloads_by_ip.check_limit(&ip_key, limit)?;
    }
    if !shares::try_count_download(&state.database.writer, &access.share.id).await? {
        return Err(AppError::Forbidden("This link has reached its download limit".to_string()));
    }
    if hourly_limit.is_some() {
        state.share_limits.downloads_by_ip.record_failure(&ip_key);
    }
    Ok(())
}

pub async fn upload_location(database: &Database, access: &SharedAccess, folder_id: &str) -> AppResult<FolderLocation> {
    if !access.link_type.allows_upload() {
        return Err(AppError::Forbidden("This link does not accept uploads".to_string()));
    }

    let folder = find_in_share(database, access, folder_id).await?;
    if !folder.is_folder() {
        return Err(AppError::Validation("Uploads go into folders".to_string()));
    }

    Ok(FolderLocation::inside(&folder))
}

pub async fn log_access(
    database: &Database,
    share: &ShareRecord,
    visitor: &Visitor<'_>,
    action: &str,
    node_id: Option<&str>,
) {
    let client_ip = visitor.client_ip.to_string();
    let entry = AccessLogEntry {
        share_id: &share.id,
        action,
        node_id,
        client_ip: &client_ip,
        user_agent: visitor.user_agent,
        uploader_name: visitor.uploader_name,
        created_at: now_unix(),
    };

    if let Err(error) = shares::log_access(&database.writer, &entry).await {
        tracing::warn!(%error, "failed to write share access log");
    }
}
