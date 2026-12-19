use sqlx::AnyPool;

use crate::db::DatabaseKind;
use crate::db::query_builder::{QueryBuilder, numbered_placeholders};
use crate::search::text_match::{fts_expression, indexed_words};

const MATCH_START: char = '\u{2}';
const MATCH_END: char = '\u{3}';
const ELLIPSIS: &str = "...";
const CHARACTERS_BEFORE_MATCH: i64 = 60;
const EXCERPT_CHARACTERS: i64 = 200;

pub async fn find(pool: &AnyPool, kind: DatabaseKind, words: &[String], node_ids: &[String]) -> sqlx::Result<Vec<(String, String)>> {
    let words = indexed_words(words);
    if words.is_empty() || node_ids.is_empty() {
        return Ok(Vec::new());
    }
    match kind {
        DatabaseKind::Sqlite => find_in_sqlite(pool, &words, node_ids).await,
        DatabaseKind::Postgres => find_in_postgres(pool, &words, node_ids).await,
    }
}

async fn find_in_sqlite(pool: &AnyPool, words: &[String], node_ids: &[String]) -> sqlx::Result<Vec<(String, String)>> {
    let expression = fts_expression(words, " OR ").unwrap_or_default();
    let placeholders = numbered_placeholders(2, node_ids.len());
    let sql = format!(
        "SELECT n.id, snippet(content_fts, 0, char(2), char(3), '{ELLIPSIS}', 16) FROM content_fts \
         JOIN nodes n ON n.rowid = content_fts.rowid \
         WHERE content_fts MATCH $1 AND n.id IN ({placeholders})"
    );
    let mut query = sqlx::query_as::<_, (String, String)>(&sql).bind(expression);
    for node_id in node_ids {
        query = query.bind(node_id);
    }
    query.fetch_all(pool).await
}

async fn find_in_postgres(pool: &AnyPool, words: &[String], node_ids: &[String]) -> sqlx::Result<Vec<(String, String)>> {
    let mut builder = QueryBuilder::new(format!(
        "SELECT node_id, SUBSTR(body, GREATEST(match_at - {CHARACTERS_BEFORE_MATCH}, 1), {EXCERPT_CHARACTERS}), \
         match_at, CHAR_LENGTH(body) FROM (SELECT node_id, body, LEAST("
    ));
    for (position, word) in words.iter().enumerate() {
        if position > 0 {
            builder.push(", ");
        }
        builder
            .push("NULLIF(STRPOS(LOWER(body), LOWER(")
            .push_bind(word.clone())
            .push(")), 0)");
    }
    builder
        .push(") AS match_at FROM content_text WHERE node_id IN (")
        .push_bind_list(node_ids.iter().cloned())
        .push(")) found WHERE match_at IS NOT NULL");

    let rows: Vec<(String, String, i64, i64)> = builder.build_query_as().fetch_all(pool).await?;
    Ok(rows
        .into_iter()
        .map(|(node_id, excerpt, match_at, body_length)| {
            let excerpt_start = (match_at - CHARACTERS_BEFORE_MATCH).max(1);
            let starts_inside = excerpt_start > 1;
            let ends_inside = body_length >= excerpt_start + EXCERPT_CHARACTERS;
            (node_id, format_excerpt(&excerpt, words, starts_inside, ends_inside))
        })
        .collect())
}

fn format_excerpt(excerpt: &str, words: &[String], starts_inside: bool, ends_inside: bool) -> String {
    let mut text = excerpt;
    if starts_inside {
        text = text.split_once(char::is_whitespace).map_or(text, |(_, rest)| rest);
    }
    if ends_inside {
        text = text.rsplit_once(char::is_whitespace).map_or(text, |(kept, _)| kept);
    }
    let mut formatted = String::new();
    if starts_inside {
        formatted.push_str(ELLIPSIS);
    }
    formatted.push_str(&highlight(text.trim(), words));
    if ends_inside {
        formatted.push_str(ELLIPSIS);
    }
    formatted
}

fn lowercase(character: char) -> char {
    character.to_lowercase().next().unwrap_or(character)
}

fn highlight(text: &str, words: &[String]) -> String {
    let characters: Vec<char> = text.chars().collect();
    let lowered: Vec<char> = characters.iter().copied().map(lowercase).collect();
    let needles: Vec<Vec<char>> = words
        .iter()
        .map(|word| word.chars().map(lowercase).collect::<Vec<char>>())
        .filter(|needle| !needle.is_empty())
        .collect();

    let mut highlighted = String::with_capacity(text.len());
    let mut index = 0;
    while index < characters.len() {
        let match_length = needles
            .iter()
            .filter(|needle| lowered[index..].starts_with(needle))
            .map(Vec::len)
            .max();
        match match_length {
            Some(length) => {
                highlighted.push(MATCH_START);
                highlighted.extend(&characters[index..index + length]);
                highlighted.push(MATCH_END);
                index += length;
            }
            None => {
                highlighted.push(characters[index]);
                index += 1;
            }
        }
    }
    highlighted
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn marks_every_match_ignoring_case() {
        let words = vec!["report".to_string()];
        assert_eq!(highlight("Report and report", &words), "\u{2}Report\u{3} and \u{2}report\u{3}");
    }

    #[test]
    fn cut_excerpts_drop_partial_words() {
        let words = vec!["budget".to_string()];
        assert_eq!(
            format_excerpt("ial budget for next year bey", &words, true, true),
            "...\u{2}budget\u{3} for next year..."
        );
    }
}
