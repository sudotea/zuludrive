use crate::error::{AppError, AppResult};

const MAX_BLOCKED_TYPES: usize = 200;
const MAX_EXTENSION_CHARACTERS: usize = 20;

pub fn clean_blocked_extensions(raw: &[String]) -> AppResult<Vec<String>> {
    let mut cleaned: Vec<String> = Vec::new();
    for entry in raw {
        let extension = entry.trim().trim_start_matches('.').to_lowercase();
        if extension.is_empty() || cleaned.contains(&extension) {
            continue;
        }
        let is_valid = extension.chars().count() <= MAX_EXTENSION_CHARACTERS
            && extension
                .chars()
                .all(|character| character.is_alphanumeric() || matches!(character, '.' | '-' | '_'));
        if !is_valid {
            return Err(AppError::Validation(format!("\"{entry}\" is not a file extension")));
        }
        cleaned.push(extension);
    }
    if cleaned.len() > MAX_BLOCKED_TYPES {
        return Err(AppError::Validation(format!(
            "At most {MAX_BLOCKED_TYPES} file types can be blocked"
        )));
    }
    Ok(cleaned)
}

pub fn blocked_extension<'a>(blocked: &'a [String], name: &str) -> Option<&'a str> {
    let lowered = name.to_lowercase();
    blocked
        .iter()
        .find(|extension| {
            lowered
                .strip_suffix(extension.as_str())
                .is_some_and(|stem| stem.len() > 1 && stem.ends_with('.'))
        })
        .map(String::as_str)
}

pub fn ensure_allowed(blocked: &[String], name: &str) -> AppResult<()> {
    match blocked_extension(blocked, name) {
        Some(extension) => Err(AppError::Validation(format!(
            "Files ending in .{extension} cannot be stored here"
        ))),
        None => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn blocked(list: &[&str]) -> Vec<String> {
        clean_blocked_extensions(&list.iter().map(|item| item.to_string()).collect::<Vec<_>>()).unwrap()
    }

    #[test]
    fn extensions_are_cleaned() {
        assert_eq!(blocked(&[" .EXE", "exe", "", "tar.gz"]), vec!["exe", "tar.gz"]);
        assert!(clean_blocked_extensions(&["bad/one".to_string()]).is_err());
    }

    #[test]
    fn matches_the_end_of_the_name_ignoring_case() {
        let list = blocked(&["exe", "tar.gz"]);
        assert_eq!(blocked_extension(&list, "Setup.EXE"), Some("exe"));
        assert_eq!(blocked_extension(&list, "backup.tar.gz"), Some("tar.gz"));
        assert_eq!(blocked_extension(&list, "notes.exe.txt"), None);
        assert_eq!(blocked_extension(&list, "exe"), None);
        assert_eq!(blocked_extension(&list, "readme"), None);
    }
}
