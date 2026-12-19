use sqlx::AnyPool;

#[derive(Debug, Clone, sqlx::FromRow, serde::Serialize, utoipa::ToSchema)]
pub struct SavedSearch {
    pub id: String,
    pub name: String,
    pub query: String,
    pub created_at: i64,
}

pub struct NewSavedSearch<'a> {
    pub id: &'a str,
    pub user_id: &'a str,
    pub name: &'a str,
    pub query: &'a str,
}

pub async fn list(pool: &AnyPool, user_id: &str) -> sqlx::Result<Vec<SavedSearch>> {
    sqlx::query_as::<_, SavedSearch>(
        "SELECT id, name, query, created_at FROM saved_searches WHERE user_id = $1 ORDER BY LOWER(name)",
    )
    .bind(user_id)
    .fetch_all(pool)
    .await
}

pub async fn count(pool: &AnyPool, user_id: &str) -> sqlx::Result<i64> {
    sqlx::query_scalar("SELECT COUNT(*) FROM saved_searches WHERE user_id = $1")
        .bind(user_id)
        .fetch_one(pool)
        .await
}

pub async fn insert(pool: &AnyPool, search: &NewSavedSearch<'_>, now: i64) -> sqlx::Result<()> {
    sqlx::query("INSERT INTO saved_searches (id, user_id, name, query, created_at) VALUES ($1, $2, $3, $4, $5)")
        .bind(search.id)
        .bind(search.user_id)
        .bind(search.name)
        .bind(search.query)
        .bind(now)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn rename(pool: &AnyPool, user_id: &str, search_id: &str, name: &str) -> sqlx::Result<bool> {
    let result = sqlx::query("UPDATE saved_searches SET name = $1 WHERE id = $2 AND user_id = $3")
        .bind(name)
        .bind(search_id)
        .bind(user_id)
        .execute(pool)
        .await?;
    Ok(result.rows_affected() == 1)
}

pub async fn delete(pool: &AnyPool, user_id: &str, search_id: &str) -> sqlx::Result<bool> {
    let result = sqlx::query("DELETE FROM saved_searches WHERE id = $1 AND user_id = $2")
        .bind(search_id)
        .bind(user_id)
        .execute(pool)
        .await?;
    Ok(result.rows_affected() == 1)
}
