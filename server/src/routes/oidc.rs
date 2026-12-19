use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::Redirect;
use axum_extra::extract::cookie::CookieJar;
use serde::{Deserialize, Serialize};

use crate::auth::client_ip::ClientIp;
use crate::auth::current_session::CurrentSession;
use crate::auth::oidc_flow::{FlowPurpose, OIDC_COOKIE_NAME, binding_cookie, binding_removal_cookie};
use crate::auth::session::{self, session_cookie};
use crate::error::{AppError, AppResult};
use crate::http::percent_encode;
use crate::routes::session::end_previous_session;
use crate::services::oidc::identities::{self, IdentityOverview};
use crate::services::oidc::provider;
use crate::services::oidc::sign_in::{self, CallbackContext, SignInOutcome};
use crate::services::oidc::{ProviderSummary, provider_summaries};
use crate::state::AppState;

const SIGN_IN_PAGE: &str = "/login";
const ACCOUNT_SETTINGS_PAGE: &str = "/settings?section=security";

#[derive(Deserialize, utoipa::IntoParams)]
#[into_params(parameter_in = Query)]
pub struct CallbackQuery {
    code: Option<String>,
    state: Option<String>,
    error: Option<String>,
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct LinkStart {
    redirect_url: String,
}

#[utoipa::path(
    get,
    path = "/api/v1/auth/providers",
    operation_id = "oidc_providers",
    tag = "oidc",
    responses((status = 200, body = Vec<ProviderSummary>))
)]
pub async fn providers(State(state): State<AppState>) -> Json<Vec<ProviderSummary>> {
    Json(provider_summaries(&state.config, &state.oidc))
}

#[utoipa::path(
    get,
    path = "/api/v1/auth/oidc/{provider_id}/start",
    operation_id = "oidc_start",
    tag = "oidc",
    params(("provider_id" = String, Path)),
    responses((status = 303, description = "Redirect to the next page"))
)]
pub async fn start(
    State(state): State<AppState>,
    cookies: CookieJar,
    Path(provider_id): Path<String>,
) -> (CookieJar, Redirect) {
    match sign_in::begin(&state, &provider_id, FlowPurpose::SignIn).await {
        Ok(started) => {
            let cookie = binding_cookie(started.browser_binding, state.config.uses_secure_cookies());
            (cookies.add(cookie), Redirect::to(&started.authorize_url))
        }
        Err(error) => (cookies, error_redirect(SIGN_IN_PAGE, "error", &error)),
    }
}

#[utoipa::path(
    post,
    path = "/api/v1/me/identities/link/{provider_id}",
    operation_id = "oidc_start_link",
    tag = "oidc",
    params(("provider_id" = String, Path)),
    responses((status = 200, body = LinkStart))
)]
pub async fn start_link(
    State(state): State<AppState>,
    current_session: CurrentSession,
    cookies: CookieJar,
    Path(provider_id): Path<String>,
) -> AppResult<(CookieJar, Json<LinkStart>)> {
    let purpose = FlowPurpose::Link {
        user_id: current_session.user.id.clone(),
    };
    let started = sign_in::begin(&state, &provider_id, purpose).await?;
    let cookie = binding_cookie(started.browser_binding, state.config.uses_secure_cookies());
    Ok((
        cookies.add(cookie),
        Json(LinkStart {
            redirect_url: started.authorize_url,
        }),
    ))
}

fn error_redirect(page: &str, parameter: &str, error: &AppError) -> Redirect {
    if let AppError::Internal(details) = error {
        tracing::error!(error = ?details, "OIDC sign-in failed");
    }
    let separator = if page.contains('?') { '&' } else { '?' };
    Redirect::to(&format!("{page}{separator}{parameter}={}", percent_encode(&error.to_string())))
}

#[utoipa::path(
    get,
    path = "/api/v1/auth/oidc/{provider_id}/callback",
    operation_id = "oidc_callback",
    tag = "oidc",
    params(("provider_id" = String, Path), CallbackQuery),
    responses((status = 303, description = "Redirect to the next page"))
)]
pub async fn callback(
    State(state): State<AppState>,
    ClientIp(client_ip): ClientIp,
    headers: HeaderMap,
    cookies: CookieJar,
    Path(provider_id): Path<String>,
    Query(query): Query<CallbackQuery>,
) -> (CookieJar, Redirect) {
    let secure = state.config.uses_secure_cookies();
    let browser_binding = cookies.get(OIDC_COOKIE_NAME).map(|cookie| cookie.value().to_string());
    let cookies = cookies.add(binding_removal_cookie(secure));

    let pending = query
        .state
        .as_deref()
        .and_then(|flow_state| state.oidc.pending_flows.take(flow_state, browser_binding.as_deref()))
        .filter(|pending| pending.provider_id == provider_id);
    let Some(pending) = pending else {
        let expired = AppError::Validation("This sign-in has expired, please try again".to_string());
        return (cookies, error_redirect(SIGN_IN_PAGE, "error", &expired));
    };

    let (return_page, error_parameter) = match pending.purpose {
        FlowPurpose::SignIn => (SIGN_IN_PAGE, "error"),
        FlowPurpose::Link { .. } => (ACCOUNT_SETTINGS_PAGE, "link_error"),
    };

    let outcome = async {
        if query.error.is_some() {
            return Err(AppError::Validation("Sign-in was cancelled".to_string()));
        }
        let code = query
            .code
            .ok_or_else(|| AppError::Validation("The provider did not return a sign-in code".to_string()))?;
        let provider = &provider::find(&state.config, &state.oidc, &provider_id)?;
        let identity =
            provider::finish(&state.config, &state.oidc, provider, code, pending.pkce_verifier, pending.nonce).await?;

        match pending.purpose {
            FlowPurpose::Link { user_id } => {
                identities::link(&state, &user_id, provider, identity, client_ip).await?;
                Ok((cookies.clone(), Redirect::to(&format!("{ACCOUNT_SETTINGS_PAGE}&linked={provider_id}"))))
            }
            FlowPurpose::SignIn => {
                end_previous_session(&state, &cookies).await?;
                let context = CallbackContext {
                    client_ip,
                    user_agent: session::user_agent_from_headers(&headers),
                };
                match sign_in::sign_in(&state, provider, identity, context).await? {
                    SignInOutcome::SignedIn { session } => {
                        let cookie = session_cookie(session.token, session.expires_at, secure);
                        Ok((cookies.clone().add(cookie), Redirect::to("/")))
                    }
                    SignInOutcome::SecondFactorRequired { challenge_token } => Ok((
                        cookies.clone(),
                        Redirect::to(&format!("{SIGN_IN_PAGE}#challenge={challenge_token}")),
                    )),
                }
            }
        }
    }
    .await;

    match outcome {
        Ok(response) => response,
        Err(error) => (cookies, error_redirect(return_page, error_parameter, &error)),
    }
}

#[utoipa::path(
    get,
    path = "/api/v1/me/identities",
    operation_id = "oidc_list_identities",
    tag = "oidc",
    responses((status = 200, body = IdentityOverview))
)]
pub async fn list_identities(
    State(state): State<AppState>,
    current_session: CurrentSession,
) -> AppResult<Json<IdentityOverview>> {
    Ok(Json(identities::overview(&state, &current_session.user).await?))
}

#[utoipa::path(
    delete,
    path = "/api/v1/me/identities/{identity_id}",
    operation_id = "oidc_unlink",
    tag = "oidc",
    params(("identity_id" = String, Path)),
    responses((status = 204, description = "Done"))
)]
pub async fn unlink(
    State(state): State<AppState>,
    ClientIp(client_ip): ClientIp,
    current_session: CurrentSession,
    Path(identity_id): Path<String>,
) -> AppResult<StatusCode> {
    identities::unlink(&state, &current_session.user, &identity_id, client_ip).await?;
    Ok(StatusCode::NO_CONTENT)
}
