use serde::Serialize;

use crate::db::admin;
use crate::error::AppResult;
use crate::state::AppState;


#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct Overview {
    pub version: &'static str,
    pub uptime_seconds: u64,
    pub storage_backend: &'static str,
    pub data_dir: String,
    pub user_count: i64,
    pub active_user_count: i64,
    pub group_count: i64,
    pub file_count: i64,
    pub folder_count: i64,
    pub version_count: i64,
    pub stored_bytes: i64,
    pub trashed_count: i64,
    pub active_link_count: i64,
    pub session_count: i64,
}

pub async fn load(state: &AppState) -> AppResult<Overview> {
    let counts = admin::overview(&state.database.reader).await?;

    Ok(Overview {
        version: env!("CARGO_PKG_VERSION"),
        uptime_seconds: state.started_at.elapsed().as_secs(),
        storage_backend: state.blob_store.label(),
        data_dir: state.config.data_dir.display().to_string(),
        user_count: counts.user_count,
        active_user_count: counts.active_user_count,
        group_count: counts.group_count,
        file_count: counts.file_count,
        folder_count: counts.folder_count,
        version_count: counts.version_count,
        stored_bytes: counts.stored_bytes,
        trashed_count: counts.trashed_count,
        active_link_count: counts.active_link_count,
        session_count: counts.session_count,
    })
}
