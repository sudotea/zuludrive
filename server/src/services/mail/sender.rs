use std::time::Duration;

use lettre::message::{Mailbox, MultiPart};
use lettre::transport::smtp::authentication::Credentials;
use lettre::{AsyncSmtpTransport, AsyncTransport, Message, Tokio1Executor};

use crate::clock::now_unix;
use crate::db::mail_log::{self, NewMailLogEntry};
use crate::error::{AppError, AppResult};
use crate::ids::new_id;
use crate::services::mail::settings::{self, MailSecurity, ReadyMailSettings};
use crate::services::mail::templates::RenderedMail;
use crate::state::AppState;

const SEND_TIMEOUT: Duration = Duration::from_secs(20);
const MAX_LOGGED_ERROR_CHARACTERS: usize = 500;

pub mod kinds {
    pub const TEST: &str = "test";
    pub const PASSWORD_RESET: &str = "password_reset";
    pub const QUOTA_WARNING: &str = "quota_warning";
    pub const INVITE: &str = "invite";
    pub const NOTIFICATION: &str = "notification";
}

fn build_message(config: &ReadyMailSettings, recipient: &str, mail: &RenderedMail) -> anyhow::Result<Message> {
    let sender_name = (!config.from_name.is_empty()).then(|| config.from_name.clone());
    let from = Mailbox::new(sender_name, config.from_address.parse()?);
    Ok(Message::builder()
        .from(from)
        .to(recipient.parse()?)
        .subject(&mail.subject)
        .multipart(MultiPart::alternative_plain_html(mail.text.clone(), mail.html.clone()))?)
}

async fn deliver(config: &ReadyMailSettings, message: Message) -> anyhow::Result<()> {
    let builder = match config.security {
        MailSecurity::Tls => AsyncSmtpTransport::<Tokio1Executor>::relay(&config.host)?,
        MailSecurity::StartTls => AsyncSmtpTransport::<Tokio1Executor>::starttls_relay(&config.host)?,
        MailSecurity::None => AsyncSmtpTransport::<Tokio1Executor>::builder_dangerous(&config.host),
    };
    let mut builder = builder.port(config.port).timeout(Some(SEND_TIMEOUT));
    if !config.username.is_empty() {
        builder = builder.credentials(Credentials::new(config.username.clone(), config.password.clone()));
    }
    builder.build().send(message).await?;
    Ok(())
}

pub async fn send(state: &AppState, recipient: &str, kind: &str, mail: RenderedMail) -> AppResult<()> {
    let Some(config) = settings::ready(state).await? else {
        return Err(AppError::Validation("Email sending is not set up".to_string()));
    };

    let result = match build_message(&config, recipient, &mail) {
        Ok(message) => deliver(&config, message).await,
        Err(error) => Err(error),
    };
    let error_text = result
        .as_ref()
        .err()
        .map(|error| error.to_string().chars().take(MAX_LOGGED_ERROR_CHARACTERS).collect::<String>());

    mail_log::insert(
        &state.database.writer,
        &NewMailLogEntry {
            id: &new_id(),
            recipient,
            subject: &mail.subject,
            kind,
            status: if error_text.is_none() { "sent" } else { "failed" },
            error: error_text.as_deref(),
            created_at: now_unix(),
        },
    )
    .await?;

    match error_text {
        None => Ok(()),
        Some(error) => Err(AppError::Validation(format!("The email could not be sent: {error}"))),
    }
}

pub fn send_in_background(state: AppState, recipient: String, kind: &'static str, mail: RenderedMail) {
    tokio::spawn(async move {
        if let Err(error) = send(&state, &recipient, kind, mail).await {
            tracing::warn!(%error, kind, "failed to send an email");
        }
    });
}
