use serde::{Deserialize, Serialize};

use crate::db::comments::CommentRow;
use crate::error::{AppError, AppResult};

const MAX_QUOTE_CHARACTERS: usize = 2000;
const MAX_SUGGESTION_CHARACTERS: usize = 5000;

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
pub struct CommentAnchor {
    pub from: i64,
    pub to: i64,
    pub quote: String,
}

#[derive(Debug, Default)]
pub struct Annotation {
    pub anchor: Option<CommentAnchor>,
    pub suggestion: Option<String>,
}

fn invalid(message: &str) -> AppError {
    AppError::Validation(message.to_string())
}

pub fn clean(anchor: Option<CommentAnchor>, suggestion: Option<String>, is_reply: bool) -> AppResult<Annotation> {
    if is_reply && (anchor.is_some() || suggestion.is_some()) {
        return Err(invalid("Replies cannot point at text in the file"));
    }
    if let Some(anchor) = &anchor {
        if anchor.from < 0 || anchor.to < anchor.from {
            return Err(invalid("The selected text is not valid"));
        }
        if anchor.quote.chars().count() > MAX_QUOTE_CHARACTERS {
            return Err(AppError::Validation(format!(
                "Select at most {MAX_QUOTE_CHARACTERS} characters to comment on"
            )));
        }
    }
    if let Some(suggestion) = &suggestion {
        let Some(anchor) = &anchor else {
            return Err(invalid("Suggestions need selected text or a cursor position"));
        };
        if suggestion.chars().count() > MAX_SUGGESTION_CHARACTERS {
            return Err(AppError::Validation(format!(
                "Suggestions can be at most {MAX_SUGGESTION_CHARACTERS} characters"
            )));
        }
        if *suggestion == anchor.quote {
            return Err(invalid("The suggestion does not change anything"));
        }
    }
    Ok(Annotation { anchor, suggestion })
}

pub fn anchor_of(row: &CommentRow) -> Option<CommentAnchor> {
    match (row.anchor_from, row.anchor_to) {
        (Some(from), Some(to)) => Some(CommentAnchor {
            from,
            to,
            quote: row.quote.clone().unwrap_or_default(),
        }),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn anchor(from: i64, to: i64, quote: &str) -> Option<CommentAnchor> {
        Some(CommentAnchor {
            from,
            to,
            quote: quote.to_string(),
        })
    }

    #[test]
    fn replies_cannot_have_anchors() {
        assert!(clean(anchor(0, 3, "abc"), None, true).is_err());
        assert!(clean(None, None, true).is_ok());
    }

    #[test]
    fn suggestions_need_an_anchor_and_a_change() {
        assert!(clean(None, Some("new".to_string()), false).is_err());
        assert!(clean(anchor(0, 3, "abc"), Some("abc".to_string()), false).is_err());
        assert!(clean(anchor(0, 3, "abc"), Some("abd".to_string()), false).is_ok());
        assert!(clean(anchor(4, 4, ""), Some("inserted".to_string()), false).is_ok());
    }

    #[test]
    fn anchors_must_be_ordered() {
        assert!(clean(anchor(5, 2, "x"), None, false).is_err());
        assert!(clean(anchor(-1, 2, "x"), None, false).is_err());
    }
}
