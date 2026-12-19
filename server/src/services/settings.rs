use crate::clock::now_unix;
use crate::config::Config;
use crate::db::{Database, settings};
use crate::error::{AppError, AppResult};
use crate::models::settings::ServerSettings;
use crate::services::files::{file_types, media_compression};
use crate::services::time_zone;

const SETTINGS_KEY: &str = "server";
const MAX_SITE_NAME_CHARACTERS: usize = 60;
const MAX_SIGN_IN_MESSAGE_CHARACTERS: usize = 500;
const MAX_ANNOUNCEMENT_CHARACTERS: usize = 1000;

pub async fn load(database: &Database, config: &Config) -> anyhow::Result<ServerSettings> {
    let defaults = ServerSettings::from_config(config);
    let Some(stored) = settings::get(&database.reader, SETTINGS_KEY).await? else {
        return Ok(defaults);
    };

    match serde_json::from_str::<ServerSettings>(&stored) {
        Ok(saved) => Ok(saved),
        Err(error) => {
            tracing::warn!(%error, "stored server settings are invalid, using defaults");
            Ok(defaults)
        }
    }
}

pub fn validate(candidate: &ServerSettings) -> AppResult<ServerSettings> {
    let mut cleaned = candidate.clone();
    cleaned.site_name = cleaned.site_name.trim().to_string();
    cleaned.office_server_url = cleaned
        .office_server_url
        .map(|address| address.trim().trim_end_matches('/').to_string())
        .filter(|address| !address.is_empty());
    if let Some(address) = &cleaned.office_server_url {
        let is_web_address = url::Url::parse(address)
            .is_ok_and(|parsed| matches!(parsed.scheme(), "http" | "https") && parsed.host_str().is_some());
        if !is_web_address {
            return Err(AppError::Validation(
                "The office server address must start with http:// or https://".to_string(),
            ));
        }
    }

    if cleaned.site_name.is_empty() || cleaned.site_name.chars().count() > MAX_SITE_NAME_CHARACTERS {
        return Err(AppError::Validation(format!(
            "Site name must be between 1 and {MAX_SITE_NAME_CHARACTERS} characters"
        )));
    }

    cleaned.sign_in_message = cleaned.sign_in_message.trim().to_string();
    if cleaned.sign_in_message.chars().count() > MAX_SIGN_IN_MESSAGE_CHARACTERS {
        return Err(AppError::Validation(format!(
            "Sign-in message can be at most {MAX_SIGN_IN_MESSAGE_CHARACTERS} characters"
        )));
    }

    cleaned.announcement_message = cleaned.announcement_message.trim().to_string();
    if cleaned.announcement_message.chars().count() > MAX_ANNOUNCEMENT_CHARACTERS {
        return Err(AppError::Validation(format!(
            "Announcement can be at most {MAX_ANNOUNCEMENT_CHARACTERS} characters"
        )));
    }

    cleaned.blocked_file_extensions = file_types::clean_blocked_extensions(&cleaned.blocked_file_extensions)?;

    cleaned.time_zone = cleaned.time_zone.trim().to_string();
    if !cleaned.time_zone.is_empty() && !time_zone::is_known(&cleaned.time_zone) {
        return Err(AppError::Validation("Choose a time zone from the list".to_string()));
    }

    let non_negative = [
        ("Default user quota", cleaned.default_user_quota_bytes),
        ("Default group quota", cleaned.default_group_quota_bytes),
    ];
    for (label, value) in non_negative {
        if value.is_some_and(|bytes| bytes < 0) {
            return Err(AppError::Validation(format!("{label} cannot be negative")));
        }
    }

    let at_least_one = [
        ("Version retention days", cleaned.version_retention_days),
        ("Version retention count", cleaned.version_retention_count),
        ("Maximum link expiry", cleaned.max_link_expiry_days),
        ("Largest file to preview", Some(cleaned.max_preview_source_megabytes)),
        ("Trash retention", cleaned.trash_retention_days),
        ("Password age", cleaned.password_max_age_days),
        ("Backup interval", cleaned.backup_interval_hours),
        ("Backups to keep", Some(cleaned.backups_to_keep)),
        ("Largest video or audio file to compress", Some(cleaned.max_media_compress_megabytes)),
    ];
    for (label, value) in at_least_one {
        if value.is_some_and(|number| number < 1) {
            return Err(AppError::Validation(format!("{label} must be at least 1")));
        }
    }

    if !crate::models::color::is_known_color(&cleaned.brand_color) {
        return Err(AppError::Validation("Choose one of the available brand colors".to_string()));
    }

    let quality_range = media_compression::MIN_QUALITY_PERCENT..=media_compression::MAX_QUALITY_PERCENT;
    if !quality_range.contains(&cleaned.image_quality_percent) {
        return Err(AppError::Validation(format!(
            "Image quality must be between {}% and {}%",
            media_compression::MIN_QUALITY_PERCENT,
            media_compression::MAX_QUALITY_PERCENT
        )));
    }

    if cleaned.share_downloads_per_hour_per_ip == Some(0) {
        return Err(AppError::Validation("Share downloads per hour must be at least 1".to_string()));
    }

    if cleaned.max_upload_bytes == Some(0) {
        return Err(AppError::Validation("Maximum upload size must be above zero".to_string()));
    }

    Ok(cleaned)
}

pub async fn save(database: &Database, candidate: &ServerSettings, updated_by: &str) -> AppResult<ServerSettings> {
    let cleaned = validate(candidate)?;
    let serialized = serde_json::to_string(&cleaned).map_err(anyhow::Error::from)?;
    settings::put(&database.writer, SETTINGS_KEY, &serialized, updated_by, now_unix()).await?;
    Ok(cleaned)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_valid() {
        assert!(validate(&ServerSettings::default()).is_ok());
    }

    #[test]
    fn bad_values_are_rejected() {
        let mut settings = ServerSettings::default();
        settings.site_name = "   ".to_string();
        assert!(validate(&settings).is_err());

        let mut settings = ServerSettings::default();
        settings.version_retention_days = Some(0);
        assert!(validate(&settings).is_err());

        let mut settings = ServerSettings::default();
        settings.default_user_quota_bytes = Some(-1);
        assert!(validate(&settings).is_err());
    }

    #[test]
    fn site_name_is_trimmed() {
        let mut settings = ServerSettings::default();
        settings.site_name = "  Family Drive ".to_string();
        assert_eq!(validate(&settings).unwrap().site_name, "Family Drive");
    }

    #[test]
    fn time_zone_must_be_known() {
        let mut settings = ServerSettings::default();
        settings.time_zone = " Europe/Berlin ".to_string();
        assert_eq!(validate(&settings).unwrap().time_zone, "Europe/Berlin");

        settings.time_zone = "Moon/Base".to_string();
        assert!(validate(&settings).is_err());
    }
}
