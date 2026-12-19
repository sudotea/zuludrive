use crate::db::DatabaseKind;
use crate::db::query_builder::QueryBuilder;
use crate::services::files::collections::escape_like;

pub const MIN_INDEXED_WORD_CHARACTERS: usize = 3;

pub fn indexed_words(words: &[String]) -> Vec<String> {
    words
        .iter()
        .filter(|word| word.chars().count() >= MIN_INDEXED_WORD_CHARACTERS)
        .cloned()
        .collect()
}

pub fn fts_expression(words: &[String], joiner: &str) -> Option<String> {
    let quoted: Vec<String> = indexed_words(words)
        .iter()
        .map(|word| format!("\"{}\"", word.replace('"', "\"\"")))
        .collect();
    (!quoted.is_empty()).then(|| quoted.join(joiner))
}

fn push_all_words_like(builder: &mut QueryBuilder<'_>, column: &str, words: &[String]) {
    builder.push("(");
    for (position, word) in words.iter().enumerate() {
        if position > 0 {
            builder.push(" AND ");
        }
        builder
            .push(format!("{column} ILIKE "))
            .push_bind(format!("%{}%", escape_like(word)))
            .push(" ESCAPE '\\'");
    }
    builder.push(")");
}

fn push_name_condition(builder: &mut QueryBuilder<'_>, kind: DatabaseKind, words: &[String]) {
    match kind {
        DatabaseKind::Sqlite => {
            builder
                .push("n.rowid IN (SELECT rowid FROM nodes_fts WHERE nodes_fts MATCH ")
                .push_bind(fts_expression(words, " AND ").unwrap_or_default())
                .push(")");
        }
        DatabaseKind::Postgres => push_all_words_like(builder, "n.name", words),
    }
}

fn push_content_condition(builder: &mut QueryBuilder<'_>, kind: DatabaseKind, words: &[String]) {
    match kind {
        DatabaseKind::Sqlite => {
            builder
                .push("n.rowid IN (SELECT rowid FROM content_fts WHERE content_fts MATCH ")
                .push_bind(fts_expression(words, " AND ").unwrap_or_default())
                .push(")");
        }
        DatabaseKind::Postgres => {
            builder.push("n.id IN (SELECT node_id FROM content_text WHERE ");
            push_all_words_like(builder, "body", words);
            builder.push(")");
        }
    }
}

pub fn push_word_match(builder: &mut QueryBuilder<'_>, kind: DatabaseKind, words: &[String], include_content: bool) {
    let words = indexed_words(words);
    if words.is_empty() {
        return;
    }
    builder.push(" AND (");
    push_name_condition(builder, kind, &words);
    if include_content {
        builder.push(" OR ");
        push_content_condition(builder, kind, &words);
    }
    builder.push(")");
}

pub fn push_content_match(builder: &mut QueryBuilder<'_>, kind: DatabaseKind, words: &[String]) {
    let words = indexed_words(words);
    if words.is_empty() {
        builder.push(" AND 1 = 0");
        return;
    }
    builder.push(" AND ");
    push_content_condition(builder, kind, &words);
}

pub fn push_name_relevance(builder: &mut QueryBuilder<'_>, kind: DatabaseKind, words: &[String]) {
    builder.push("(");
    push_name_condition(builder, kind, &indexed_words(words));
    builder.push(")");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn short_words_are_left_for_like_matching() {
        assert_eq!(fts_expression(&["ab".to_string()], " AND "), None);
        assert_eq!(
            fts_expression(&["report".to_string(), "q\"3".to_string()], " AND "),
            Some("\"report\" AND \"q\"\"3\"".to_string())
        );
    }
}
