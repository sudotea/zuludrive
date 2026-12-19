use axum::body::Bytes;
use futures_util::Stream;
use tokio::io::AsyncReadExt;

use crate::clock::now_unix;
use crate::db::{Database, users};
use crate::error::{AppError, AppResult};
use crate::http::body::read_limited;
use crate::ids::is_valid_id;
use crate::models::user::{User, UserProfile};
use crate::services::previews::image_thumbnail;
use crate::storage::BlobStore;

const MAX_AVATAR_BYTES: usize = 10 * 1024 * 1024;
const AVATAR_EDGE_PIXELS: u32 = 512;

pub struct AvatarImage {
    pub bytes: Vec<u8>,
    pub mime: &'static str,
}

pub fn detect_image_mime(bytes: &[u8]) -> Option<&'static str> {
    if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        return Some("image/png");
    }
    if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
        return Some("image/jpeg");
    }
    if bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a") {
        return Some("image/gif");
    }
    if bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        return Some("image/webp");
    }
    None
}

pub async fn replace<S, E>(database: &Database, blob_store: &BlobStore, user: &User, body: S) -> AppResult<UserProfile>
where
    S: Stream<Item = Result<Bytes, E>>,
    E: std::fmt::Display,
{
    let original = read_limited(body, MAX_AVATAR_BYTES, "Profile photos must be 10 MB or smaller").await?;
    if detect_image_mime(&original).is_none() {
        return Err(AppError::Validation("Use a PNG, JPEG, GIF or WebP image".to_string()));
    }
    let bytes = tokio::task::spawn_blocking(move || image_thumbnail::render(&original, AVATAR_EDGE_PIXELS))
        .await
        .map_err(|error| AppError::Internal(error.into()))?
        .map_err(|_| AppError::Validation("This image could not be read".to_string()))?
        .bytes;

    let mut pending = blob_store.begin().await?;
    if let Err(error) = pending.write(&bytes).await {
        blob_store.abort(pending).await;
        return Err(error.into());
    }
    let blob_id = blob_store.commit(pending).await?;

    users::set_avatar(&database.writer, &user.id, Some(&blob_id), now_unix()).await?;
    remove_old(blob_store, user.avatar_blob_id.as_deref()).await;

    let saved = users::find_by_id(&database.writer, &user.id)
        .await?
        .ok_or(AppError::NotFound)?;
    Ok(UserProfile::from(&saved))
}

pub async fn remove(database: &Database, blob_store: &BlobStore, user: &User) -> AppResult<()> {
    users::set_avatar(&database.writer, &user.id, None, now_unix()).await?;
    remove_old(blob_store, user.avatar_blob_id.as_deref()).await;
    Ok(())
}

async fn remove_old(blob_store: &BlobStore, old_blob_id: Option<&str>) {
    if let Some(old_blob_id) = old_blob_id {
        if let Err(error) = blob_store.delete(old_blob_id).await {
            tracing::warn!(error = ?error, "failed to delete old profile photo");
        }
    }
}

pub async fn load(database: &Database, blob_store: &BlobStore, user_id: &str) -> AppResult<AvatarImage> {
    if !is_valid_id(user_id) {
        return Err(AppError::NotFound);
    }
    let owner = users::find_by_id(&database.reader, user_id)
        .await?
        .ok_or(AppError::NotFound)?;
    let blob_id = owner.avatar_blob_id.ok_or(AppError::NotFound)?;

    let mut reader = blob_store.open(&blob_id, None).await?;
    let mut bytes = Vec::new();
    reader.read_to_end(&mut bytes).await?;
    let mime = detect_image_mime(&bytes).ok_or(AppError::NotFound)?;
    Ok(AvatarImage { bytes, mime })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn image_types_are_detected_by_content() {
        assert_eq!(detect_image_mime(b"\x89PNG\r\n\x1a\nrest"), Some("image/png"));
        assert_eq!(detect_image_mime(&[0xFF, 0xD8, 0xFF, 0xE0]), Some("image/jpeg"));
        assert_eq!(detect_image_mime(b"GIF89a..."), Some("image/gif"));
        assert_eq!(detect_image_mime(b"RIFF\x00\x00\x00\x00WEBPVP8 "), Some("image/webp"));
        assert_eq!(detect_image_mime(b"<svg xmlns=..."), None);
    }
}
