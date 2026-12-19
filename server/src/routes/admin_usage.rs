use axum::Json;
use axum::extract::State;
use serde::Serialize;

use crate::auth::admin_session::AdminSession;
use crate::db::nodes;
use crate::error::AppResult;
use crate::services::profile::overview::{CategoryUsage, category_usage};
use crate::state::AppState;

#[derive(Serialize, utoipa::ToSchema)]
pub struct SiteStorageUsage {
    pub current_bytes: i64,
    pub old_version_bytes: i64,
    pub trash_bytes: i64,
    pub categories: Vec<CategoryUsage>,
}

#[utoipa::path(
    get,
    path = "/api/v1/admin/storage/usage",
    operation_id = "admin_storage_usage",
    tag = "admin",
    responses((status = 200, body = SiteStorageUsage))
)]
pub async fn usage(State(state): State<AppState>, _admin: AdminSession) -> AppResult<Json<SiteStorageUsage>> {
    let breakdown = nodes::site_storage_breakdown(&state.database.reader).await?;
    let categories = category_usage(nodes::site_storage_by_category(&state.database.reader).await?);
    Ok(Json(SiteStorageUsage {
        current_bytes: breakdown.current_bytes,
        old_version_bytes: breakdown.old_version_bytes,
        trash_bytes: breakdown.trash_bytes,
        categories,
    }))
}
