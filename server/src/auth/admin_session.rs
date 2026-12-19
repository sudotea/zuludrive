use axum::extract::FromRequestParts;
use axum::http::request::Parts;

use crate::auth::current_session::CurrentSession;
use crate::error::AppError;
use crate::state::AppState;

pub struct AdminSession(pub CurrentSession);

impl FromRequestParts<AppState> for AdminSession {
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, Self::Rejection> {
        let current_session = CurrentSession::from_request_parts(parts, state).await?;
        if !current_session.user.is_admin {
            return Err(AppError::NotFound);
        }
        Ok(Self(current_session))
    }
}
