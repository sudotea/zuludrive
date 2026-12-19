use serde::Serialize;

pub use crate::config::MailSecurity;
use crate::error::AppResult;
use crate::state::AppState;

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct MailStatus {
    pub is_configured: bool,
    pub host: Option<String>,
    pub port: u16,
    pub security: MailSecurity,
    pub has_username: bool,
    pub has_password: bool,
    pub from_address: Option<String>,
    pub from_name: String,
}

pub struct ReadyMailSettings {
    pub host: String,
    pub port: u16,
    pub security: MailSecurity,
    pub username: String,
    pub password: String,
    pub from_address: String,
    pub from_name: String,
}

fn clean(value: &Option<String>) -> Option<String> {
    value.as_deref().map(str::trim).filter(|value| !value.is_empty()).map(str::to_string)
}

pub fn status(state: &AppState) -> MailStatus {
    let mail = &state.config.mail;
    let host = clean(&mail.host);
    let from_address = clean(&mail.from_address);
    MailStatus {
        is_configured: host.is_some() && from_address.is_some(),
        host,
        port: mail.port.unwrap_or_else(|| mail.security.default_port()),
        security: mail.security,
        has_username: !mail.username.is_empty(),
        has_password: !mail.password.is_empty(),
        from_address,
        from_name: mail.from_name.trim().to_string(),
    }
}

pub async fn ready(state: &AppState) -> AppResult<Option<ReadyMailSettings>> {
    let mail = &state.config.mail;
    let (Some(host), Some(from_address)) = (clean(&mail.host), clean(&mail.from_address)) else {
        return Ok(None);
    };
    Ok(Some(ReadyMailSettings {
        host,
        port: mail.port.unwrap_or_else(|| mail.security.default_port()),
        security: mail.security,
        username: mail.username.clone(),
        password: mail.password.clone(),
        from_address,
        from_name: mail.from_name.trim().to_string(),
    }))
}

pub async fn is_enabled(state: &AppState) -> bool {
    status(state).is_configured
}
