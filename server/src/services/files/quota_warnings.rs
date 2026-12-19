use crate::db::{nodes, users};
use crate::models::node::Owner;
use crate::services::mail::sender::{self, kinds};
use crate::services::mail::settings as mail_settings;
use crate::services::mail::templates::{self, Branding};
use crate::services::notifications::{self, Notice, kinds_of};
use crate::state::AppState;

const WARNING_LEVELS: [i64; 2] = [95, 80];
const BYTES_PER_MEGABYTE: f64 = 1024.0 * 1024.0;

fn level_for(used_bytes: i64, quota_bytes: i64) -> i64 {
    let percent = used_bytes.saturating_mul(100) / quota_bytes.max(1);
    WARNING_LEVELS.into_iter().find(|level| percent >= *level).unwrap_or(0)
}

pub async fn check(state: AppState, owner: Owner) {
    let Owner::User(user_id) = owner else {
        return;
    };
    if let Err(error) = check_user(&state, &user_id).await {
        tracing::warn!(%error, "failed to check quota warnings");
    }
}

async fn check_user(state: &AppState, user_id: &str) -> anyhow::Result<()> {
    let Some(user) = users::find_by_id(&state.database.reader, user_id).await? else {
        return Ok(());
    };
    let Some(quota_bytes) = user.quota_bytes else {
        return Ok(());
    };
    let used_bytes = nodes::storage_used(&state.database.reader, &Owner::User(user.id.clone())).await?;
    let level = level_for(used_bytes, quota_bytes);
    if level == user.quota_warning_level {
        return Ok(());
    }
    users::set_quota_warning_level(&state.database.writer, &user.id, level).await?;
    if level <= user.quota_warning_level {
        return Ok(());
    }
    notifications::notify(
        state,
        &user.id,
        Notice {
            kind: kinds_of::QUOTA_WARNING,
            title: format!("Your storage is {level}% full"),
            body: "Empty the trash or remove old versions to free space.".to_string(),
            link: Some("/settings?section=storage".to_string()),
            actor: None,
        },
    )
    .await;
    if !mail_settings::is_enabled(state).await {
        return Ok(());
    }

    let branding = Branding::from_settings(&state.settings());
    let used_percent = (used_bytes.saturating_mul(100) / quota_bytes.max(1)).clamp(0, 100) as u8;
    let link = state.config.public_url.as_deref().map(|url| format!("{}/settings?section=storage", url.trim_end_matches('/')));
    let mail = templates::quota_warning(
        &branding,
        level,
        &format!("{:.0} MB", used_bytes as f64 / BYTES_PER_MEGABYTE),
        &format!("{:.0} MB", quota_bytes as f64 / BYTES_PER_MEGABYTE),
        used_percent,
        link.as_deref(),
    )?;
    sender::send_in_background(state.clone(), user.email.clone(), kinds::QUOTA_WARNING, mail);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn levels_follow_thresholds() {
        assert_eq!(level_for(50, 100), 0);
        assert_eq!(level_for(80, 100), 80);
        assert_eq!(level_for(97, 100), 95);
        assert_eq!(level_for(150, 100), 95);
    }
}
