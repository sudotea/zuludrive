use serde::{Deserialize, Serialize};

use crate::error::{AppError, AppResult};

pub const MAX_UPLOADER_NAME_CHARACTERS: usize = 80;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum UploaderNameMode {
    #[default]
    Off,
    Optional,
    Required,
}

impl UploaderNameMode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::Optional => "optional",
            Self::Required => "required",
        }
    }

    pub fn parse(value: &str) -> Self {
        match value {
            "optional" => Self::Optional,
            "required" => Self::Required,
            _ => Self::Off,
        }
    }
}

pub fn clean(mode: UploaderNameMode, submitted: Option<&str>) -> AppResult<Option<String>> {
    if mode == UploaderNameMode::Off {
        return Ok(None);
    }
    let cleaned: String = submitted
        .unwrap_or_default()
        .chars()
        .filter(|character| !character.is_control())
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    if cleaned.chars().count() > MAX_UPLOADER_NAME_CHARACTERS {
        return Err(AppError::Validation(format!(
            "Your name can be at most {MAX_UPLOADER_NAME_CHARACTERS} characters"
        )));
    }
    if cleaned.is_empty() {
        return match mode {
            UploaderNameMode::Required => Err(AppError::Validation("Enter your name before uploading".to_string())),
            _ => Ok(None),
        };
    }
    Ok(Some(cleaned))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn off_ignores_the_name() {
        assert_eq!(clean(UploaderNameMode::Off, Some("Alex")).unwrap(), None);
    }

    #[test]
    fn names_are_tidied() {
        let cleaned = clean(UploaderNameMode::Optional, Some("  Alex \n  Doe\u{7} ")).unwrap();
        assert_eq!(cleaned.as_deref(), Some("Alex Doe"));
    }

    #[test]
    fn required_names_must_be_present() {
        assert!(clean(UploaderNameMode::Required, Some("   ")).is_err());
        assert!(clean(UploaderNameMode::Required, None).is_err());
        assert_eq!(clean(UploaderNameMode::Optional, None).unwrap(), None);
    }

    #[test]
    fn long_names_are_rejected() {
        let long_name = "a".repeat(MAX_UPLOADER_NAME_CHARACTERS + 1);
        assert!(clean(UploaderNameMode::Optional, Some(&long_name)).is_err());
    }
}
