use sqlx::AnyExecutor;

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct BrandingAssetRow {
    pub mime: String,
    pub bytes: Vec<u8>,
    pub updated_at: i64,
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct BrandingVersionRow {
    pub kind: String,
    pub updated_at: i64,
}

pub async fn find<'e, E: AnyExecutor<'e>>(executor: E, kind: &str) -> sqlx::Result<Option<BrandingAssetRow>> {
    sqlx::query_as::<_, BrandingAssetRow>("SELECT mime, bytes, updated_at FROM branding_assets WHERE kind = $1")
        .bind(kind)
        .fetch_optional(executor)
        .await
}

pub async fn versions<'e, E: AnyExecutor<'e>>(executor: E) -> sqlx::Result<Vec<BrandingVersionRow>> {
    sqlx::query_as::<_, BrandingVersionRow>("SELECT kind, updated_at FROM branding_assets")
        .fetch_all(executor)
        .await
}

pub async fn put<'e, E: AnyExecutor<'e>>(
    executor: E,
    kind: &str,
    mime: &str,
    bytes: &[u8],
    updated_at: i64,
) -> sqlx::Result<()> {
    sqlx::query(
        "INSERT INTO branding_assets (kind, mime, bytes, updated_at) VALUES ($1, $2, $3, $4) \
         ON CONFLICT (kind) DO UPDATE SET mime = excluded.mime, bytes = excluded.bytes, updated_at = excluded.updated_at",
    )
    .bind(kind)
    .bind(mime)
    .bind(bytes)
    .bind(updated_at)
    .execute(executor)
    .await?;
    Ok(())
}

pub async fn delete<'e, E: AnyExecutor<'e>>(executor: E, kind: &str) -> sqlx::Result<()> {
    sqlx::query("DELETE FROM branding_assets WHERE kind = $1")
        .bind(kind)
        .execute(executor)
        .await?;
    Ok(())
}
