use serde::Deserialize;

use crate::clock::now_unix;
use crate::db::Database;
use crate::db::saved_searches::{self, NewSavedSearch, SavedSearch};
use crate::error::{AppError, AppResult};
use crate::ids::new_id;
use crate::models::user::User;

const MAX_SAVED_SEARCHES: i64 = 50;
const MAX_NAME_CHARACTERS: usize = 80;
const MAX_QUERY_CHARACTERS: usize = 2000;

#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct SavedSearchInput {
    pub name: String,
    pub query: String,
}

#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct SavedSearchRename {
    pub name: String,
}

fn clean_name(name: &str) -> AppResult<String> {
    let trimmed = name.trim();
    if trimmed.is_empty() || trimmed.chars().count() > MAX_NAME_CHARACTERS {
        return Err(AppError::Validation(format!(
            "Names must be 1 to {MAX_NAME_CHARACTERS} characters"
        )));
    }
    Ok(trimmed.to_string())
}

fn clean_query(query: &str) -> AppResult<String> {
    let trimmed = query.trim().trim_start_matches('?');
    if trimmed.is_empty() || trimmed.chars().count() > MAX_QUERY_CHARACTERS {
        return Err(AppError::Validation("This search cannot be saved".to_string()));
    }
    Ok(trimmed.to_string())
}

pub async fn list(database: &Database, user: &User) -> AppResult<Vec<SavedSearch>> {
    Ok(saved_searches::list(&database.reader, &user.id).await?)
}

pub async fn create(database: &Database, user: &User, input: SavedSearchInput) -> AppResult<SavedSearch> {
    let name = clean_name(&input.name)?;
    let query = clean_query(&input.query)?;
    if saved_searches::count(&database.reader, &user.id).await? >= MAX_SAVED_SEARCHES {
        return Err(AppError::Validation(format!(
            "You can save at most {MAX_SAVED_SEARCHES} searches"
        )));
    }
    let id = new_id();
    let now = now_unix();
    saved_searches::insert(
        &database.writer,
        &NewSavedSearch {
            id: &id,
            user_id: &user.id,
            name: &name,
            query: &query,
        },
        now,
    )
    .await?;
    Ok(SavedSearch {
        id,
        name,
        query,
        created_at: now,
    })
}

pub async fn rename(database: &Database, user: &User, search_id: &str, input: SavedSearchRename) -> AppResult<()> {
    let name = clean_name(&input.name)?;
    if !saved_searches::rename(&database.writer, &user.id, search_id, &name).await? {
        return Err(AppError::NotFound);
    }
    Ok(())
}

pub async fn delete(database: &Database, user: &User, search_id: &str) -> AppResult<()> {
    if !saved_searches::delete(&database.writer, &user.id, search_id).await? {
        return Err(AppError::NotFound);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn queries_drop_the_question_mark() {
        assert_eq!(clean_query("?q=report&type=pdf").unwrap(), "q=report&type=pdf");
        assert!(clean_query("  ").is_err());
        assert!(clean_name(&"x".repeat(MAX_NAME_CHARACTERS + 1)).is_err());
    }
}
