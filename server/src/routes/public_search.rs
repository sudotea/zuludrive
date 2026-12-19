use axum::Json;
use axum::extract::{Path, Query, State};
use axum_extra::extract::cookie::CookieJar;
use serde::Deserialize;

use crate::auth::client_ip::ClientIp;
use crate::error::AppResult;
use crate::services::sharing::public;
use crate::services::sharing::public_search::{self, SharedSearchResults};
use crate::state::AppState;

#[derive(Deserialize, utoipa::IntoParams)]
#[into_params(parameter_in = Query)]
pub struct SharedSearchQuery {
    #[serde(default)]
    q: String,
}

#[utoipa::path(
    get,
    path = "/api/v1/public/shares/{token}/search",
    operation_id = "public_search_search",
    tag = "public_shares",
    params(("token" = String, Path), SharedSearchQuery),
    responses((status = 200, body = SharedSearchResults))
)]
pub async fn search(
    State(state): State<AppState>,
    ClientIp(client_ip): ClientIp,
    cookies: CookieJar,
    Path(token): Path<String>,
    Query(query): Query<SharedSearchQuery>,
) -> AppResult<Json<SharedSearchResults>> {
    let access = public::resolve(&state, &token, &cookies, client_ip).await?;
    let include_content = state.settings().content_search_enabled;
    Ok(Json(public_search::search(&state.database, &access, &query.q, include_content).await?))
}
