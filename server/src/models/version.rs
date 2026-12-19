#[derive(Debug, Clone, sqlx::FromRow)]
pub struct FileVersion {
    pub id: String,
    pub blob_id: String,
    pub size_bytes: i64,
    pub sha256: String,
    pub mime: Option<String>,
}
