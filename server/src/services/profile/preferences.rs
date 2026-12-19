use serde::{Deserialize, Serialize};

use crate::clock::now_unix;
use crate::db::{Database, preferences};
use crate::error::{AppError, AppResult};

pub const PREFERENCES_KEY: &str = "app";
pub const TRASH_RETENTION_CHOICES: &[i64] = &[1, 7, 14, 30, 60, 90];

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum Theme {
    #[default]
    Light,
    Dark,
    System,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum Accent {
    #[default]
    Site,
    Indigo,
    Blue,
    Violet,
    Teal,
    Green,
    Orange,
    Rose,
    Slate,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum Density {
    #[default]
    Compact,
    Comfortable,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum DefaultView {
    #[default]
    Grid,
    List,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum SortField {
    #[default]
    Name,
    Modified,
    Size,
    Type,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum SortDirection {
    #[default]
    Ascending,
    Descending,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
pub enum Locale {
    #[default]
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "en-US")]
    EnglishUnitedStates,
    #[serde(rename = "en-GB")]
    EnglishUnitedKingdom,
    #[serde(rename = "de-DE")]
    German,
    #[serde(rename = "fr-FR")]
    French,
    #[serde(rename = "es-ES")]
    Spanish,
    #[serde(rename = "it-IT")]
    Italian,
    #[serde(rename = "nl-NL")]
    Dutch,
    #[serde(rename = "pt-BR")]
    PortugueseBrazil,
    #[serde(rename = "sv-SE")]
    Swedish,
    #[serde(rename = "pl-PL")]
    Polish,
    #[serde(rename = "ja-JP")]
    Japanese,
    #[serde(rename = "zh-CN")]
    ChineseSimplified,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum DateFormat {
    #[default]
    Medium,
    Numeric,
    Iso,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum TimeFormat {
    #[default]
    Auto,
    TwelveHour,
    TwentyFourHour,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum TimeZoneSource {
    #[default]
    Instance,
    Device,
}

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(default)]
pub struct UserPreferences {
    pub theme: Theme,
    pub accent: Accent,
    pub density: Density,
    pub default_view: DefaultView,
    pub default_sort: SortField,
    pub default_sort_direction: SortDirection,
    pub show_hidden_files: bool,
    pub locale: Locale,
    pub date_format: DateFormat,
    pub time_format: TimeFormat,
    pub time_zone_source: TimeZoneSource,
    pub confirm_before_trash: bool,
    pub email_when_shared: bool,
    pub email_on_link_upload: bool,
    pub trash_retention_days: Option<i64>,
    pub show_recent_files: bool,
}

impl Default for UserPreferences {
    fn default() -> Self {
        Self {
            theme: Theme::default(),
            accent: Accent::default(),
            density: Density::default(),
            default_view: DefaultView::default(),
            default_sort: SortField::default(),
            default_sort_direction: SortDirection::default(),
            show_hidden_files: false,
            locale: Locale::default(),
            date_format: DateFormat::default(),
            time_format: TimeFormat::default(),
            time_zone_source: TimeZoneSource::default(),
            confirm_before_trash: false,
            email_when_shared: true,
            email_on_link_upload: false,
            trash_retention_days: None,
            show_recent_files: true,
        }
    }
}

pub async fn load(database: &Database, user_id: &str) -> AppResult<UserPreferences> {
    let stored = preferences::get(&database.reader, user_id, PREFERENCES_KEY).await?;
    Ok(stored
        .and_then(|value| serde_json::from_str(&value).ok())
        .unwrap_or_default())
}

pub async fn save(database: &Database, user_id: &str, updated: &UserPreferences) -> AppResult<UserPreferences> {
    if updated
        .trash_retention_days
        .is_some_and(|days| !TRASH_RETENTION_CHOICES.contains(&days))
    {
        return Err(AppError::Validation("Choose how often the trash empties from the list".to_string()));
    }
    let serialized = serde_json::to_string(updated)
        .map_err(|error| AppError::Internal(anyhow::Error::new(error)))?;
    preferences::put(&database.writer, user_id, PREFERENCES_KEY, &serialized, now_unix()).await?;
    Ok(updated.clone())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_fields_use_defaults() {
        let parsed: UserPreferences = serde_json::from_str(r#"{"theme":"dark"}"#).unwrap();
        assert_eq!(parsed.theme, Theme::Dark);
        assert_eq!(parsed.accent, Accent::Site);
        assert_eq!(parsed.default_view, DefaultView::Grid);
        assert_eq!(parsed.default_sort, SortField::Name);
        assert_eq!(parsed.locale, Locale::Auto);
        assert!(!parsed.show_hidden_files);
    }

    #[test]
    fn region_values_round_trip() {
        let parsed: UserPreferences =
            serde_json::from_str(r#"{"locale":"en-GB","date_format":"iso","time_format":"twenty_four_hour"}"#).unwrap();
        assert_eq!(parsed.locale, Locale::EnglishUnitedKingdom);
        assert_eq!(parsed.date_format, DateFormat::Iso);
        assert_eq!(parsed.time_format, TimeFormat::TwentyFourHour);
        let serialized = serde_json::to_string(&parsed).unwrap();
        assert!(serialized.contains(r#""locale":"en-GB""#));
    }

    #[test]
    fn unknown_locale_is_rejected() {
        assert!(serde_json::from_str::<UserPreferences>(r#"{"locale":"xx-YY"}"#).is_err());
    }

    #[test]
    fn trash_retention_is_optional() {
        let parsed: UserPreferences = serde_json::from_str(r#"{"trash_retention_days":7}"#).unwrap();
        assert_eq!(parsed.trash_retention_days, Some(7));
        assert_eq!(UserPreferences::default().trash_retention_days, None);
    }

    #[test]
    fn unknown_values_are_rejected() {
        assert!(serde_json::from_str::<UserPreferences>(r#"{"accent":"neon"}"#).is_err());
    }
}
