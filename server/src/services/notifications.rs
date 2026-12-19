use std::time::Duration;

use serde::Serialize;

use crate::clock::now_unix;
use crate::db::notifications::{self, NewNotification};
use crate::db::{Database, users};
use crate::error::AppResult;
use crate::events::LiveEvent;
use crate::ids::new_id;
use crate::models::user::{User, avatar_url};
use crate::services::mail::sender::{self, kinds};
use crate::services::mail::settings as mail_settings;
use crate::services::mail::templates::{self, Branding};
use crate::services::profile::preferences::{self, UserPreferences};
use crate::state::AppState;

const LIST_LIMIT: i64 = 50;
const KEEP_DAYS: i64 = 90;
const SECONDS_PER_DAY: i64 = 86_400;
const CLEANUP_INTERVAL: Duration = Duration::from_secs(6 * 60 * 60);

pub mod kinds_of {
    pub const SHARED_WITH_YOU: &str = "shared_with_you";
    pub const LINK_UPLOAD: &str = "link_upload";
    pub const QUOTA_WARNING: &str = "quota_warning";
    pub const ADDED_TO_GROUP: &str = "added_to_group";
    pub const COMMENT: &str = "comment";
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct NotificationView {
    pub id: String,
    pub kind: String,
    pub title: String,
    pub body: String,
    pub link: Option<String>,
    pub actor_name: Option<String>,
    pub actor_avatar_url: Option<String>,
    pub is_read: bool,
    pub created_at: i64,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct NotificationList {
    pub unread_count: i64,
    pub items: Vec<NotificationView>,
}

pub struct Notice<'a> {
    pub kind: &'a str,
    pub title: String,
    pub body: String,
    pub link: Option<String>,
    pub actor: Option<&'a User>,
}

fn wants_email(kind: &str, preferences: &UserPreferences) -> bool {
    match kind {
        kinds_of::SHARED_WITH_YOU | kinds_of::ADDED_TO_GROUP => preferences.email_when_shared,
        kinds_of::LINK_UPLOAD => preferences.email_on_link_upload,
        _ => false,
    }
}

pub async fn notify(state: &AppState, recipient_id: &str, notice: Notice<'_>) {
    if notice.actor.is_some_and(|actor| actor.id == recipient_id) {
        return;
    }
    let inserted = notifications::insert(
        &state.database.writer,
        &NewNotification {
            id: &new_id(),
            user_id: recipient_id,
            kind: notice.kind,
            title: &notice.title,
            body: &notice.body,
            link: notice.link.as_deref(),
            actor_user_id: notice.actor.map(|actor| actor.id.as_str()),
            created_at: now_unix(),
        },
    )
    .await;
    if let Err(error) = inserted {
        tracing::warn!(%error, "failed to save a notification");
        return;
    }
    state.events.publish(LiveEvent::NotificationsChanged {
        user_id: recipient_id.to_string(),
    });

    if let Err(error) = email_copy(state, recipient_id, &notice).await {
        tracing::warn!(%error, "failed to email a notification");
    }
}

async fn email_copy(state: &AppState, recipient_id: &str, notice: &Notice<'_>) -> AppResult<()> {
    let user_preferences = preferences::load(&state.database, recipient_id).await?;
    if !wants_email(notice.kind, &user_preferences) || !mail_settings::is_enabled(state).await {
        return Ok(());
    }
    let Some(recipient) = users::find_by_id(&state.database.reader, recipient_id).await? else {
        return Ok(());
    };
    let branding = Branding::from_settings(&state.settings());
    let link = match (&state.config.public_url, &notice.link) {
        (Some(public_url), Some(path)) => Some(format!("{}{path}", public_url.trim_end_matches('/'))),
        _ => None,
    };
    let mail = templates::notification(&branding, &notice.title, &notice.body, link.as_deref())?;
    sender::send_in_background(state.clone(), recipient.email, kinds::NOTIFICATION, mail);
    Ok(())
}

pub async fn list(database: &Database, user: &User) -> AppResult<NotificationList> {
    let rows = notifications::list(&database.reader, &user.id, LIST_LIMIT).await?;
    let unread_count = notifications::unread_count(&database.reader, &user.id).await?;
    Ok(NotificationList {
        unread_count,
        items: rows
            .into_iter()
            .map(|row| NotificationView {
                actor_avatar_url: row
                    .actor_user_id
                    .as_deref()
                    .and_then(|actor_id| avatar_url(actor_id, row.actor_avatar_blob_id.as_deref())),
                id: row.id,
                kind: row.kind,
                title: row.title,
                body: row.body,
                link: row.link,
                actor_name: row.actor_name,
                is_read: row.read_at.is_some(),
                created_at: row.created_at,
            })
            .collect(),
    })
}

pub async fn mark_read(state: &AppState, user: &User, notification_id: Option<&str>) -> AppResult<()> {
    notifications::mark_read(&state.database.writer, &user.id, notification_id, now_unix()).await?;
    state.events.publish(LiveEvent::NotificationsChanged { user_id: user.id.clone() });
    Ok(())
}

pub fn spawn_cleanup(database: Database) {
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(CLEANUP_INTERVAL);
        loop {
            interval.tick().await;
            let cutoff = now_unix() - KEEP_DAYS * SECONDS_PER_DAY;
            if let Err(error) = notifications::delete_older_than(&database.writer, cutoff).await {
                tracing::warn!(%error, "failed to remove old notifications");
            }
        }
    });
}
