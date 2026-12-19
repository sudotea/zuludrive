use axum::Json;
use axum::http::header::RETRY_AFTER;
use axum::http::{HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use serde::Serialize;

pub type AppResult<T> = Result<T, AppError>;

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("{0}")]
    Validation(String),

    #[error("Authentication required")]
    Unauthorized,

    #[error("Invalid email or password")]
    InvalidCredentials,

    #[error("{0}")]
    Forbidden(String),

    #[error("Not found")]
    NotFound,

    #[error("{0}")]
    Conflict(String),

    #[error("{0}")]
    NameTaken(String),

    #[error("Not enough storage space left")]
    QuotaExceeded,

    #[error("File is larger than the maximum upload size")]
    FileTooLarge,

    #[error("This file was rejected because a virus was found ({0})")]
    VirusFound(String),

    #[error("The virus scanner is not available right now, try again later")]
    VirusScanUnavailable,

    #[error("This link is protected by a password")]
    PasswordRequired,

    #[error("This link has expired")]
    LinkExpired,

    #[error("That code is not valid")]
    InvalidSecondFactor,

    #[error("Turn on two-step sign-in to continue")]
    TwoFactorSetupRequired,

    #[error("Choose a new password to continue")]
    PasswordChangeRequired,

    #[error("This item is protected by a password")]
    Locked,

    #[error("Too many attempts, try again later")]
    RateLimited { retry_after_seconds: u64 },

    #[error("Internal server error")]
    Internal(#[from] anyhow::Error),
}

impl From<sqlx::Error> for AppError {
    fn from(error: sqlx::Error) -> Self {
        Self::Internal(anyhow::Error::new(error))
    }
}

impl From<std::io::Error> for AppError {
    fn from(error: std::io::Error) -> Self {
        Self::Internal(anyhow::Error::new(error))
    }
}

impl AppError {
    fn status_and_code(&self) -> (StatusCode, &'static str) {
        match self {
            Self::Validation(_) => (StatusCode::BAD_REQUEST, "invalid_input"),
            Self::Unauthorized => (StatusCode::UNAUTHORIZED, "unauthorized"),
            Self::InvalidCredentials => (StatusCode::UNAUTHORIZED, "invalid_credentials"),
            Self::Forbidden(_) => (StatusCode::FORBIDDEN, "forbidden"),
            Self::NotFound => (StatusCode::NOT_FOUND, "not_found"),
            Self::Conflict(_) => (StatusCode::CONFLICT, "conflict"),
            Self::NameTaken(_) => (StatusCode::CONFLICT, "name_taken"),
            Self::QuotaExceeded => (StatusCode::PAYLOAD_TOO_LARGE, "quota_exceeded"),
            Self::FileTooLarge => (StatusCode::PAYLOAD_TOO_LARGE, "file_too_large"),
            Self::VirusFound(_) => (StatusCode::UNPROCESSABLE_ENTITY, "virus_found"),
            Self::VirusScanUnavailable => (StatusCode::SERVICE_UNAVAILABLE, "virus_scan_unavailable"),
            Self::PasswordRequired => (StatusCode::UNAUTHORIZED, "password_required"),
            Self::LinkExpired => (StatusCode::GONE, "link_expired"),
            Self::InvalidSecondFactor => (StatusCode::UNAUTHORIZED, "invalid_code"),
            Self::TwoFactorSetupRequired => (StatusCode::FORBIDDEN, "two_factor_setup_required"),
            Self::PasswordChangeRequired => (StatusCode::FORBIDDEN, "password_change_required"),
            Self::Locked => (StatusCode::LOCKED, "node_locked"),
            Self::RateLimited { .. } => (StatusCode::TOO_MANY_REQUESTS, "rate_limited"),
            Self::Internal(_) => (StatusCode::INTERNAL_SERVER_ERROR, "internal_error"),
        }
    }
}

#[derive(Serialize)]
struct ErrorBody {
    error: ErrorDetail,
}

#[derive(Serialize)]
struct ErrorDetail {
    code: &'static str,
    message: String,
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        if let Self::Internal(error) = &self {
            tracing::error!(error = ?error, "request failed");
        }

        let (status, code) = self.status_and_code();
        let body = ErrorBody {
            error: ErrorDetail {
                code,
                message: self.to_string(),
            },
        };
        let mut response = (status, Json(body)).into_response();

        if let Self::RateLimited { retry_after_seconds } = self {
            response
                .headers_mut()
                .insert(RETRY_AFTER, HeaderValue::from(retry_after_seconds));
        }

        response
    }
}
