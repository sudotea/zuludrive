use sqlx::AnyExecutor;

use crate::db::Flag;

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct OidcProviderRow {
    pub id: String,
    pub display_name: String,
    pub issuer_url: String,
    pub client_id: String,
    pub client_secret_encrypted: String,
    #[sqlx(try_from = "Flag")]
    pub auto_create_accounts: bool,
    #[sqlx(try_from = "Flag")]
    pub enabled: bool,
}

pub struct ProviderFields<'a> {
    pub display_name: &'a str,
    pub issuer_url: &'a str,
    pub client_id: &'a str,
    pub client_secret_encrypted: &'a str,
    pub auto_create_accounts: bool,
    pub enabled: bool,
}

const COLUMNS: &str = "id, display_name, issuer_url, client_id, client_secret_encrypted, auto_create_accounts, enabled";

pub async fn list<'e, E: AnyExecutor<'e>>(executor: E) -> sqlx::Result<Vec<OidcProviderRow>> {
    let sql = format!("SELECT {COLUMNS} FROM oidc_providers ORDER BY LOWER(display_name)");
    sqlx::query_as::<_, OidcProviderRow>(&sql).fetch_all(executor).await
}

pub async fn find<'e, E: AnyExecutor<'e>>(executor: E, provider_id: &str) -> sqlx::Result<Option<OidcProviderRow>> {
    let sql = format!("SELECT {COLUMNS} FROM oidc_providers WHERE id = $1");
    sqlx::query_as::<_, OidcProviderRow>(&sql)
        .bind(provider_id)
        .fetch_optional(executor)
        .await
}

pub async fn insert<'e, E: AnyExecutor<'e>>(
    executor: E,
    provider_id: &str,
    fields: &ProviderFields<'_>,
    created_at: i64,
) -> sqlx::Result<()> {
    sqlx::query(
        "INSERT INTO oidc_providers (id, display_name, issuer_url, client_id, client_secret_encrypted, \
         auto_create_accounts, enabled, created_at, updated_at) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)",
    )
    .bind(provider_id)
    .bind(fields.display_name)
    .bind(fields.issuer_url)
    .bind(fields.client_id)
    .bind(fields.client_secret_encrypted)
    .bind(Flag(fields.auto_create_accounts))
    .bind(Flag(fields.enabled))
    .bind(created_at)
    .bind(created_at)
    .execute(executor)
    .await?;
    Ok(())
}

pub async fn update<'e, E: AnyExecutor<'e>>(
    executor: E,
    provider_id: &str,
    fields: &ProviderFields<'_>,
    updated_at: i64,
) -> sqlx::Result<u64> {
    let result = sqlx::query(
        "UPDATE oidc_providers SET display_name = $1, issuer_url = $2, client_id = $3, client_secret_encrypted = $4, \
         auto_create_accounts = $5, enabled = $6, updated_at = $7 WHERE id = $8",
    )
    .bind(fields.display_name)
    .bind(fields.issuer_url)
    .bind(fields.client_id)
    .bind(fields.client_secret_encrypted)
    .bind(Flag(fields.auto_create_accounts))
    .bind(Flag(fields.enabled))
    .bind(updated_at)
    .bind(provider_id)
    .execute(executor)
    .await?;
    Ok(result.rows_affected())
}

pub async fn count_users_relying_on<'e, E: AnyExecutor<'e>>(executor: E, provider_id: &str) -> sqlx::Result<i64> {
    sqlx::query_scalar(
        "SELECT COUNT(*) FROM user_identities i JOIN users u ON u.id = i.user_id \
         WHERE i.provider = $1 AND u.password_hash IS NULL \
         AND NOT EXISTS (SELECT 1 FROM user_identities other \
            WHERE other.user_id = i.user_id AND other.provider <> i.provider)",
    )
    .bind(provider_id)
    .fetch_one(executor)
    .await
}

pub async fn delete<'e, E: AnyExecutor<'e>>(executor: E, provider_id: &str) -> sqlx::Result<u64> {
    let result = sqlx::query("DELETE FROM oidc_providers WHERE id = $1")
        .bind(provider_id)
        .execute(executor)
        .await?;
    Ok(result.rows_affected())
}
