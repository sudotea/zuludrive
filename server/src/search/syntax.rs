use time::{Date, Month, OffsetDateTime};

use crate::search::query::{OwnerScope, Range, SearchQuery, SortField};

const SECONDS_PER_HOUR: i64 = 3600;
const SECONDS_PER_DAY: i64 = 86_400;

#[derive(Debug, Clone, Copy)]
pub struct SearchClock {
    pub now: i64,
    pub utc_offset_seconds: i64,
}

impl SearchClock {
    fn local_now(self) -> i64 {
        self.now + self.utc_offset_seconds
    }
}

const CATEGORY_ALIASES: &[(&str, &str)] = &[
    ("document", "document"),
    ("documents", "document"),
    ("doc", "document"),
    ("docs", "document"),
    ("spreadsheet", "spreadsheet"),
    ("spreadsheets", "spreadsheet"),
    ("sheet", "spreadsheet"),
    ("presentation", "presentation"),
    ("presentations", "presentation"),
    ("drawing", "drawing"),
    ("drawings", "drawing"),
    ("slides", "presentation"),
    ("pdf", "pdf"),
    ("image", "image"),
    ("images", "image"),
    ("photo", "image"),
    ("photos", "image"),
    ("picture", "image"),
    ("video", "video"),
    ("videos", "video"),
    ("audio", "audio"),
    ("music", "audio"),
    ("archive", "archive"),
    ("archives", "archive"),
    ("zip", "archive"),
    ("code", "code"),
    ("text", "text"),
];

struct Token {
    text: String,
    is_negated: bool,
    is_literal: bool,
}

fn tokenize(input: &str) -> Vec<Token> {
    let mut tokens = Vec::new();
    let mut current = String::new();
    let mut in_quotes = false;
    let mut is_literal = false;

    let finish = |current: &mut String, is_literal: &mut bool, tokens: &mut Vec<Token>| {
        if !current.is_empty() {
            let is_negated = current.starts_with('-') && current.len() > 1;
            let text = if is_negated { current[1..].to_string() } else { current.clone() };
            tokens.push(Token {
                text,
                is_negated,
                is_literal: *is_literal,
            });
        }
        current.clear();
        *is_literal = false;
    };

    for character in input.chars() {
        match character {
            '"' => {
                if !in_quotes && (current.is_empty() || current == "-") {
                    is_literal = true;
                }
                in_quotes = !in_quotes;
            }
            character if character.is_whitespace() && !in_quotes => finish(&mut current, &mut is_literal, &mut tokens),
            character => current.push(character),
        }
    }
    finish(&mut current, &mut is_literal, &mut tokens);
    tokens
}

pub fn parse_bytes(value: &str) -> Option<i64> {
    let lowered = value.trim().to_lowercase();
    let split_at = lowered
        .find(|character: char| !(character.is_ascii_digit() || character == '.'))
        .unwrap_or(lowered.len());
    let (number, unit) = lowered.split_at(split_at);
    let number: f64 = number.parse().ok()?;
    let multiplier: f64 = match unit.trim() {
        "" | "b" => 1.0,
        "k" | "kb" => 1024.0,
        "m" | "mb" => 1024.0 * 1024.0,
        "g" | "gb" => 1024.0 * 1024.0 * 1024.0,
        "t" | "tb" => 1024.0 * 1024.0 * 1024.0 * 1024.0,
        _ => return None,
    };
    Some((number * multiplier) as i64)
}

fn parse_age_seconds(value: &str) -> Option<i64> {
    let split_at = value.find(|character: char| !character.is_ascii_digit())?;
    let (number, unit) = value.split_at(split_at);
    let number: i64 = number.parse().ok()?;
    let unit_seconds = match unit {
        "h" => SECONDS_PER_HOUR,
        "d" => SECONDS_PER_DAY,
        "w" => 7 * SECONDS_PER_DAY,
        "m" | "mo" => 30 * SECONDS_PER_DAY,
        "y" => 365 * SECONDS_PER_DAY,
        _ => return None,
    };
    Some(number * unit_seconds)
}

fn parse_date(value: &str, clock: SearchClock) -> Option<i64> {
    let mut parts = value.split('-');
    let year: i32 = parts.next()?.parse().ok()?;
    let month: u8 = parts.next()?.parse().ok()?;
    let day: u8 = parts.next()?.parse().ok()?;
    let date = Date::from_calendar_date(year, Month::try_from(month).ok()?, day).ok()?;
    Some(date.midnight().assume_utc().unix_timestamp() - clock.utc_offset_seconds)
}

fn start_of_today(clock: SearchClock) -> i64 {
    let local_now = clock.local_now();
    local_now - local_now.rem_euclid(SECONDS_PER_DAY) - clock.utc_offset_seconds
}

fn start_of_year(clock: SearchClock) -> Option<i64> {
    let year = OffsetDateTime::from_unix_timestamp(clock.local_now()).ok()?.year();
    let local_midnight = Date::from_calendar_date(year, Month::January, 1).ok()?.midnight().assume_utc().unix_timestamp();
    Some(local_midnight - clock.utc_offset_seconds)
}

fn split_comparison(value: &str) -> (&str, &str) {
    for prefix in [">=", "<=", ">", "<", "gt", "lt"] {
        if let Some(rest) = value.strip_prefix(prefix) {
            return (prefix, rest);
        }
    }
    ("", value)
}

fn split_range(value: &str) -> Option<(&str, &str)> {
    value.split_once("..").or_else(|| {
        let separator = value.char_indices().skip(1).find(|(_, character)| *character == '-').map(|(index, _)| index)?;
        let (start, end) = value.split_at(separator);
        let looks_like_date = start.len() == 4 && start.chars().all(|character| character.is_ascii_digit());
        (!looks_like_date).then(|| (start, &end[1..]))
    })
}

pub fn parse_size_range(value: &str) -> Option<Range> {
    if let Some((start, end)) = split_range(value) {
        return Some(Range {
            min: parse_bytes(start),
            max: parse_bytes(end),
        });
    }
    let (comparison, rest) = split_comparison(value);
    let bytes = parse_bytes(rest)?;
    Some(match comparison {
        "<" | "<=" | "lt" => Range { min: None, max: Some(bytes) },
        _ => Range { min: Some(bytes), max: None },
    })
}

pub fn parse_date_range(value: &str, clock: SearchClock) -> Option<Range> {
    match value {
        "today" => return Some(Range { min: Some(start_of_today(clock)), max: None }),
        "yesterday" => {
            let today = start_of_today(clock);
            return Some(Range { min: Some(today - SECONDS_PER_DAY), max: Some(today) });
        }
        "week" => return Some(Range { min: Some(clock.now - 7 * SECONDS_PER_DAY), max: None }),
        "month" => return Some(Range { min: Some(clock.now - 30 * SECONDS_PER_DAY), max: None }),
        "year" => return Some(Range { min: start_of_year(clock), max: None }),
        _ => {}
    }
    if let Some((start, end)) = value.split_once("..") {
        return Some(Range {
            min: parse_date(start, clock),
            max: parse_date(end, clock).map(|end| end + SECONDS_PER_DAY),
        });
    }
    let (comparison, rest) = split_comparison(value);
    if let Some(age) = parse_age_seconds(rest) {
        let boundary = clock.now - age;
        return Some(match comparison {
            ">" | ">=" | "gt" => Range { min: None, max: Some(boundary) },
            _ => Range { min: Some(boundary), max: None },
        });
    }
    let day_start = parse_date(rest, clock)?;
    Some(match comparison {
        ">" | ">=" | "gt" => Range { min: Some(day_start), max: None },
        "<" | "<=" | "lt" => Range { min: None, max: Some(day_start) },
        _ => Range { min: Some(day_start), max: Some(day_start + SECONDS_PER_DAY) },
    })
}

pub fn apply(query: &mut SearchQuery, key: &str, value: &str, clock: SearchClock) -> bool {
    let value = value.trim();
    let lowered = value.to_lowercase();
    match key {
        "type" => {
            for part in lowered.split(',').map(str::trim).filter(|part| !part.is_empty()) {
                match part {
                    "folder" | "folders" => query.folders_only = true,
                    "file" | "files" => query.files_only = true,
                    other => match CATEGORY_ALIASES.iter().find(|(alias, _)| *alias == other) {
                        Some((_, category)) => query.categories.push((*category).to_string()),
                        None => return false,
                    },
                }
            }
            true
        }
        "ext" => {
            query.extensions.extend(
                lowered
                    .split(',')
                    .map(|extension| extension.trim().trim_start_matches('.').to_string())
                    .filter(|extension| !extension.is_empty()),
            );
            true
        }
        "size" => parse_size_range(&lowered).map(|range| query.size = range).is_some(),
        "modified" => parse_date_range(&lowered, clock).map(|range| query.modified = range).is_some(),
        "created" => parse_date_range(&lowered, clock).map(|range| query.created = range).is_some(),
        "opened" => parse_date_range(&lowered, clock).map(|range| query.opened = range).is_some(),
        "on" => parse_date_range(&lowered, clock).map(|range| query.modified = range).is_some(),
        "before" => parse_date_range(&lowered, clock)
            .and_then(|day| day.min)
            .map(|start| query.modified = Range { min: None, max: Some(start) })
            .is_some(),
        "after" => parse_date_range(&lowered, clock)
            .and_then(|day| day.max)
            .map(|end| query.modified = Range { min: Some(end), max: None })
            .is_some(),
        "larger" => parse_bytes(&lowered).map(|bytes| query.size.min = Some(bytes)).is_some(),
        "smaller" => parse_bytes(&lowered).map(|bytes| query.size.max = Some(bytes)).is_some(),
        "doc" => {
            query.content_words.extend(value.split_whitespace().map(str::to_string));
            !value.is_empty()
        }
        "is" | "has" => {
            for part in lowered.split(',').map(str::trim) {
                match part {
                    "starred" => query.starred = true,
                    "shared" => query.shared = true,
                    "trashed" | "trash" => query.trashed = true,
                    "versions" => query.has_versions = true,
                    "folder" => query.folders_only = true,
                    "file" => query.files_only = true,
                    _ => return false,
                }
            }
            true
        }
        "tag" => {
            query.tags.extend(value.split(',').map(str::trim).filter(|tag| !tag.is_empty()).map(str::to_string));
            true
        }
        "in" => {
            query.folder = (!value.is_empty()).then(|| value.to_string());
            true
        }
        "owner" => match lowered.as_str() {
            "me" => {
                query.owner = OwnerScope::Me;
                true
            }
            "anyone" | "any" | "all" => {
                query.owner = OwnerScope::Anyone;
                true
            }
            _ => false,
        },
        "sort" => SortField::parse(&lowered).map(|sort| query.sort = sort).is_some(),
        "order" => match lowered.as_str() {
            "asc" => {
                query.descending = Some(false);
                true
            }
            "desc" => {
                query.descending = Some(true);
                true
            }
            _ => false,
        },
        _ => false,
    }
}

#[cfg(test)]
pub fn parse(input: &str, clock: SearchClock) -> SearchQuery {
    let mut query = SearchQuery::default();
    parse_into(&mut query, input, clock);
    query
}

pub fn parse_into(query: &mut SearchQuery, input: &str, clock: SearchClock) {
    for token in tokenize(input) {
        if token.text.is_empty() {
            continue;
        }
        if !token.is_negated && !token.is_literal {
            if let Some((key, value)) = token.text.split_once(':') {
                if apply(query, &key.to_lowercase(), value, clock) {
                    continue;
                }
            }
        }
        if token.is_negated {
            query.excluded_words.push(token.text);
        } else {
            query.words.push(token.text);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: i64 = 1_750_000_000;
    const CLOCK: SearchClock = SearchClock { now: NOW, utc_offset_seconds: 0 };

    #[test]
    fn plain_words_and_phrases() {
        let query = parse(r#"tax "annual report" -draft"#, CLOCK);
        assert_eq!(query.words, vec!["tax", "annual report"]);
        assert_eq!(query.excluded_words, vec!["draft"]);
    }

    #[test]
    fn filters_are_recognised() {
        let query = parse(r#"type:pdf ext:.png size:>10mb modified:<7d in:"Work stuff" is:starred tag:tax owner:anyone sort:size order:asc"#, CLOCK);
        assert_eq!(query.categories, vec!["pdf"]);
        assert_eq!(query.extensions, vec!["png"]);
        assert_eq!(query.size.min, Some(10 * 1024 * 1024));
        assert_eq!(query.modified.min, Some(NOW - 7 * SECONDS_PER_DAY));
        assert_eq!(query.folder.as_deref(), Some("Work stuff"));
        assert!(query.starred);
        assert_eq!(query.tags, vec!["tax"]);
        assert_eq!(query.owner, OwnerScope::Anyone);
        assert_eq!(query.sort, SortField::Size);
        assert!(!query.is_descending());
        assert!(query.words.is_empty());
    }

    #[test]
    fn quoted_filters_are_plain_text() {
        let query = parse(r#""type:pdf" notes"#, CLOCK);
        assert_eq!(query.words, vec!["type:pdf", "notes"]);
        assert!(query.categories.is_empty());
    }

    #[test]
    fn unknown_filters_become_words() {
        let query = parse("colour:red type:spaceship", CLOCK);
        assert_eq!(query.words, vec!["colour:red", "type:spaceship"]);
    }

    #[test]
    fn size_ranges_and_presets() {
        assert_eq!(parse_size_range("1mb-100mb").unwrap().max, Some(100 * 1024 * 1024));
        assert_eq!(parse_size_range("lt1mb").unwrap().max, Some(1024 * 1024));
        assert_eq!(parse_size_range("gt1gb").unwrap().min, Some(1024 * 1024 * 1024));
        assert!(parse_size_range("huge").is_none());
    }

    #[test]
    fn date_forms() {
        assert_eq!(parse_date_range(">30d", CLOCK).unwrap().max, Some(NOW - 30 * SECONDS_PER_DAY));
        let day = parse_date_range("2024-01-15", CLOCK).unwrap();
        assert_eq!(day.max.unwrap() - day.min.unwrap(), SECONDS_PER_DAY);
        let span = parse_date_range("2024-01-01..2024-01-31", CLOCK).unwrap();
        assert!(span.min.unwrap() < span.max.unwrap());
        assert!(parse_date_range("today", CLOCK).unwrap().min.unwrap() <= NOW);
    }

    #[test]
    fn shortcut_filters_set_dates_sizes_and_text() {
        let query = parse(r#"on:2024-01-15 larger:10mb smaller:1gb doc:"quarterly plan""#, CLOCK);
        let day = parse_date_range("2024-01-15", CLOCK).unwrap();
        assert_eq!(query.modified, day);
        assert_eq!(query.size.min, Some(10 * 1024 * 1024));
        assert_eq!(query.size.max, Some(1024 * 1024 * 1024));
        assert_eq!(query.content_words, vec!["quarterly".to_string(), "plan".to_string()]);
        assert!(query.words.is_empty());

        assert_eq!(parse("before:2024-01-15", CLOCK).modified, Range { min: None, max: day.min });
        assert_eq!(parse("after:2024-01-15", CLOCK).modified, Range { min: day.max, max: None });
    }

    #[test]
    fn opened_filter_uses_date_forms() {
        let query = parse("report opened:<7d", CLOCK);
        assert_eq!(query.words, vec!["report".to_string()]);
        assert_eq!(query.opened.min, Some(NOW - 7 * SECONDS_PER_DAY));
        assert!(!query.is_empty());
    }

    #[test]
    fn day_boundaries_follow_the_time_zone() {
        let two_hours_ahead = SearchClock { now: NOW, utc_offset_seconds: 2 * SECONDS_PER_HOUR };
        let today_utc = parse_date_range("today", CLOCK).unwrap().min.unwrap();
        let today_local = parse_date_range("today", two_hours_ahead).unwrap().min.unwrap();
        assert!(today_local <= NOW && NOW - today_local < SECONDS_PER_DAY);
        assert_eq!((today_local + 2 * SECONDS_PER_HOUR).rem_euclid(SECONDS_PER_DAY), 0);
        assert_ne!(today_utc, today_local);

        let day = parse_date_range("2024-01-15", two_hours_ahead).unwrap();
        let day_utc = parse_date_range("2024-01-15", CLOCK).unwrap();
        assert_eq!(day_utc.min.unwrap() - day.min.unwrap(), 2 * SECONDS_PER_HOUR);
    }

    #[test]
    fn parser_never_panics_on_odd_input() {
        for input in ["", "\"", "-", "::", "type:", "size:>", "\"unclosed phrase", "-\"x\"", "in:\"\"", "🙂 type:pdf"] {
            let _ = parse(input, CLOCK);
        }
    }
}
