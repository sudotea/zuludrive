use crate::db::{Database, versions};
use crate::error::{AppError, AppResult};
use crate::models::node::Node;
use crate::models::user::User;
use crate::models::version::FileVersion;
use crate::services::files::access::{self, Access};
use crate::services::files::locks;

pub struct DownloadTarget {
    pub node: Node,
    pub version: FileVersion,
}

pub async fn find_target(
    database: &Database,
    user: &User,
    file_id: &str,
    version_id: Option<&str>,
) -> AppResult<DownloadTarget> {
    let node = access::load_node(database, user, file_id, Access::View).await?;
    locks::ensure_unlocked(database, user, &node.id).await?;
    if !node.is_file() {
        return Err(AppError::Validation(
            "Folders are downloaded as an archive".to_string(),
        ));
    }

    let version_id = match version_id {
        Some(version_id) => version_id.to_string(),
        None => node.current_version_id.clone().ok_or(AppError::NotFound)?,
    };

    let version = versions::find_for_node(&database.reader, &node.id, &version_id)
        .await?
        .ok_or(AppError::NotFound)?;

    Ok(DownloadTarget { node, version })
}
