use serde::{Deserialize, Serialize};
use unicode_normalization::UnicodeNormalization;

use crate::db::{Database, nodes};
use crate::error::{AppError, AppResult};
use crate::models::node::Node;
use crate::services::files::access::FolderLocation;

const MAX_NAME_BYTES: usize = 255;
const MAX_NUMBERED_ATTEMPTS: u32 = 1000;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum OnConflict {
    #[default]
    Fail,
    Replace,
    KeepBoth,
    Skip,
}

impl OnConflict {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Fail => "fail",
            Self::Replace => "replace",
            Self::KeepBoth => "keep_both",
            Self::Skip => "skip",
        }
    }

    pub fn parse(value: &str) -> Self {
        match value {
            "replace" => Self::Replace,
            "keep_both" => Self::KeepBoth,
            "skip" => Self::Skip,
            _ => Self::Fail,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum WriteOutcome {
    Created,
    Replaced,
    Skipped,
}

pub enum NamePlan {
    Use(String),
    Replace(Node),
    Skip(Node),
}

pub fn validate_name(raw_name: &str) -> AppResult<String> {
    let name: String = raw_name.nfc().collect();

    if name.trim().is_empty() {
        return Err(AppError::Validation("Name cannot be empty".to_string()));
    }
    if name == "." || name == ".." {
        return Err(AppError::Validation("This name is reserved".to_string()));
    }
    if name.len() > MAX_NAME_BYTES {
        return Err(AppError::Validation(format!(
            "Name must be at most {MAX_NAME_BYTES} bytes"
        )));
    }
    if name.chars().any(|character| character == '/' || character.is_control()) {
        return Err(AppError::Validation(
            "Name cannot contain slashes or control characters".to_string(),
        ));
    }

    Ok(name)
}

pub fn name_taken_error(name: &str) -> AppError {
    AppError::NameTaken(format!("An item named \"{name}\" already exists here"))
}

pub fn map_unique_violation(error: sqlx::Error, name: &str) -> AppError {
    let is_unique_violation = error
        .as_database_error()
        .is_some_and(|database_error| database_error.is_unique_violation());

    if is_unique_violation {
        name_taken_error(name)
    } else {
        error.into()
    }
}

pub async fn plan_name(
    database: &Database,
    location: &FolderLocation,
    name: &str,
    incoming_is_folder: bool,
    on_conflict: OnConflict,
    moving_node_id: Option<&str>,
) -> AppResult<NamePlan> {
    let existing =
        nodes::find_live_child(&database.reader, &location.owner, location.parent_id.as_deref(), name)
            .await?;

    let Some(existing) = existing else {
        return Ok(NamePlan::Use(name.to_string()));
    };

    if moving_node_id == Some(existing.id.as_str()) {
        return Ok(NamePlan::Use(name.to_string()));
    }

    match on_conflict {
        OnConflict::Fail => Err(name_taken_error(name)),
        OnConflict::Skip => Ok(NamePlan::Skip(existing)),
        OnConflict::KeepBoth => {
            let available = available_name(database, location, name, incoming_is_folder).await?;
            Ok(NamePlan::Use(available))
        }
        OnConflict::Replace if existing.is_folder() || incoming_is_folder => Err(AppError::NameTaken(
            "Folders cannot be replaced. Choose keep both or skip.".to_string(),
        )),
        OnConflict::Replace => Ok(NamePlan::Replace(existing)),
    }
}

async fn available_name(
    database: &Database,
    location: &FolderLocation,
    name: &str,
    is_folder: bool,
) -> AppResult<String> {
    for number in 1..=MAX_NUMBERED_ATTEMPTS {
        let candidate = numbered_name(name, number, is_folder);
        let taken = nodes::find_live_child(
            &database.reader,
            &location.owner,
            location.parent_id.as_deref(),
            &candidate,
        )
        .await?
        .is_some();

        if !taken {
            return Ok(candidate);
        }
    }

    Err(name_taken_error(name))
}

fn numbered_name(name: &str, number: u32, is_folder: bool) -> String {
    let split = if is_folder {
        None
    } else {
        name.rsplit_once('.').filter(|(stem, _)| !stem.is_empty())
    };

    match split {
        Some((stem, extension)) => format!("{stem} ({number}).{extension}"),
        None => format!("{name} ({number})"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valid_names_pass() {
        assert_eq!(validate_name("Report 2026.pdf").unwrap(), "Report 2026.pdf");
        assert_eq!(validate_name(".bashrc").unwrap(), ".bashrc");
    }

    #[test]
    fn names_are_normalized_to_nfc() {
        let decomposed = "Cafe\u{0301}";
        assert_eq!(validate_name(decomposed).unwrap(), "Caf\u{00e9}");
    }

    #[test]
    fn invalid_names_are_rejected() {
        assert!(validate_name("").is_err());
        assert!(validate_name("   ").is_err());
        assert!(validate_name(".").is_err());
        assert!(validate_name("..").is_err());
        assert!(validate_name("a/b").is_err());
        assert!(validate_name("bad\u{0000}name").is_err());
        assert!(validate_name("line\nbreak").is_err());
        assert!(validate_name(&"x".repeat(256)).is_err());
    }

    #[test]
    fn numbered_names_keep_extension_for_files() {
        assert_eq!(numbered_name("photo.jpg", 1, false), "photo (1).jpg");
        assert_eq!(numbered_name("archive.tar.gz", 2, false), "archive.tar (2).gz");
        assert_eq!(numbered_name(".env", 1, false), ".env (1)");
        assert_eq!(numbered_name("v1.2", 1, true), "v1.2 (1)");
    }
}
