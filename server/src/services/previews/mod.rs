pub mod archive_contents;
pub mod audio_cover;
pub mod blob_reader;
pub mod heif_image;
pub mod image_thumbnail;
pub mod libreoffice;
pub mod office_server;
pub mod packed_listing;
pub mod pdf_page;
pub mod raw_photo;
pub mod sources;
pub mod sweeper;
pub mod tiff_directory;
pub mod video_frame;
pub mod worker;
pub mod zip_listing;

use std::sync::Arc;

use axum::body::Bytes;
use futures_util::Stream;
use image::DynamicImage;
use tokio::sync::{Notify, Semaphore};

use crate::clock::now_unix;
use crate::db::{previews, versions};
use crate::db::previews::{ReadyPreview, STATUS_READY};
use crate::error::{AppError, AppResult};
use crate::http::body::read_limited;
use crate::models::user::User;
use crate::services::files::access::{self, Access};
use crate::models::version::FileVersion;
use crate::state::AppState;

const MAX_CONCURRENT_RENDERS: usize = 2;
const MAX_ERROR_CHARACTERS: usize = 300;
const MAX_CLIENT_THUMBNAIL_BYTES: usize = 4 * 1024 * 1024;
const CLIENT_THUMBNAIL_CATEGORIES: &[&str] = &["video", "drawing"];
const ALL_SIZES: [PreviewSize; 2] = [PreviewSize::Small, PreviewSize::Large];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PreviewSize {
    Small,
    Large,
}

impl PreviewSize {
    pub fn parse(value: Option<&str>) -> AppResult<Self> {
        match value.unwrap_or("small") {
            "small" => Ok(Self::Small),
            "large" => Ok(Self::Large),
            _ => Err(AppError::Validation("Size must be small or large".to_string())),
        }
    }

    fn key(self) -> &'static str {
        match self {
            Self::Small => "small",
            Self::Large => "large",
        }
    }

    fn max_edge(self) -> u32 {
        match self {
            Self::Small => 320,
            Self::Large => 1600,
        }
    }
}

pub struct PreviewGenerator {
    permits: Semaphore,
    wake: Notify,
}

impl Default for PreviewGenerator {
    fn default() -> Self {
        Self {
            permits: Semaphore::new(MAX_CONCURRENT_RENDERS),
            wake: Notify::new(),
        }
    }
}

impl PreviewGenerator {
    pub fn running(&self) -> usize {
        MAX_CONCURRENT_RENDERS - self.permits.available_permits()
    }

    pub fn capacity(&self) -> usize {
        MAX_CONCURRENT_RENDERS
    }
}

pub struct StoredPreview {
    pub blob_id: String,
    pub mime: String,
}

async fn existing(state: &AppState, version_id: &str, size: PreviewSize) -> AppResult<Option<StoredPreview>> {
    let Some(record) = previews::find(&state.database.reader, version_id, size.key()).await? else {
        return Ok(None);
    };
    if record.status != STATUS_READY {
        return Err(AppError::NotFound);
    }
    match (record.blob_id, record.mime) {
        (Some(blob_id), Some(mime)) => Ok(Some(StoredPreview { blob_id, mime })),
        _ => Err(AppError::NotFound),
    }
}

async fn store_rendered(
    state: &AppState,
    version: &FileVersion,
    size: PreviewSize,
    rendered: image_thumbnail::RenderedImage,
) -> AppResult<StoredPreview> {
    let mut pending = state.blob_store.begin().await?;
    if let Err(error) = pending.write(&rendered.bytes).await {
        state.blob_store.abort(pending).await;
        return Err(error.into());
    }
    let blob_id = state.blob_store.commit(pending).await?;

    let was_inserted = previews::insert_ready(
        &state.database.writer,
        &ReadyPreview {
            version_id: &version.id,
            size: size.key(),
            blob_id: &blob_id,
            mime: rendered.mime,
            width: rendered.width,
            height: rendered.height,
            created_at: now_unix(),
        },
    )
    .await?;

    if !was_inserted {
        let _ = state.blob_store.delete(&blob_id).await;
        return existing(state, &version.id, size).await?.ok_or(AppError::NotFound);
    }
    Ok(StoredPreview {
        blob_id,
        mime: rendered.mime.to_string(),
    })
}

async fn record_failure(state: &AppState, version: &FileVersion, error: &anyhow::Error) -> AppResult<()> {
    let message: String = format!("{error:#}").chars().take(MAX_ERROR_CHARACTERS).collect();
    tracing::debug!(version_id = %version.id, %message, "could not render a preview");
    for size in ALL_SIZES {
        if previews::find(&state.database.reader, &version.id, size.key()).await?.is_none() {
            previews::insert_failed(&state.database.writer, &version.id, size.key(), &message, now_unix()).await?;
        }
    }
    Ok(())
}

async fn store_all_sizes(state: &AppState, version: &FileVersion, base: DynamicImage) -> anyhow::Result<()> {
    let base = Arc::new(base);
    for size in ALL_SIZES {
        if previews::find(&state.database.reader, &version.id, size.key()).await?.is_some() {
            continue;
        }
        let image = Arc::clone(&base);
        let max_edge = size.max_edge();
        let rendered = tokio::task::spawn_blocking(move || image_thumbnail::encode(&image, max_edge))
            .await
            .map_err(|_| anyhow::anyhow!("the preview encoder stopped unexpectedly"))??;
        store_rendered(state, version, size, rendered).await?;
    }
    Ok(())
}

pub async fn thumbnail(state: &AppState, version: &FileVersion, size: PreviewSize) -> AppResult<StoredPreview> {
    if let Some(stored) = existing(state, &version.id, size).await? {
        return Ok(stored);
    }
    let Some(source_kind) = sources::detect_for_version(state, version) else {
        return Err(AppError::NotFound);
    };

    let _permit = state
        .previews
        .permits
        .acquire()
        .await
        .map_err(|error| AppError::Internal(error.into()))?;

    if let Some(stored) = existing(state, &version.id, size).await? {
        return Ok(stored);
    }

    let outcome = match sources::base_image(state, source_kind, version).await {
        Ok(base) => store_all_sizes(state, version, base).await,
        Err(error) => Err(error),
    };
    if let Err(error) = outcome {
        record_failure(state, version, &error).await?;
    }
    existing(state, &version.id, size).await?.ok_or(AppError::NotFound)
}

pub async fn store_client_thumbnail<S, E>(state: &AppState, user: &User, file_id: &str, body: S) -> AppResult<()>
where
    S: Stream<Item = Result<Bytes, E>>,
    E: std::fmt::Display,
{
    let node = access::load_node(&state.database, user, file_id, Access::Edit).await?;
    if !node.is_file() || !CLIENT_THUMBNAIL_CATEGORIES.contains(&node.category.as_str()) {
        return Err(AppError::Validation("Thumbnails can only be sent for videos and drawings".to_string()));
    }
    let version_id = node.current_version_id.clone().ok_or(AppError::NotFound)?;
    let version = versions::find_for_node(&state.database.reader, &node.id, &version_id)
        .await?
        .ok_or(AppError::NotFound)?;

    let image_bytes = read_limited(body, MAX_CLIENT_THUMBNAIL_BYTES, "Thumbnails must be 4 MB or smaller").await?;

    let _permit = state
        .previews
        .permits
        .acquire()
        .await
        .map_err(|error| AppError::Internal(error.into()))?;

    for size in ALL_SIZES {
        let record = previews::find(&state.database.reader, &version.id, size.key()).await?;
        match record {
            Some(record) if record.status == STATUS_READY => continue,
            Some(_) => previews::delete(&state.database.writer, &version.id, size.key()).await?,
            None => {}
        }

        let source = image_bytes.clone();
        let max_edge = size.max_edge();
        let rendered = tokio::task::spawn_blocking(move || image_thumbnail::render(&source, max_edge))
            .await
            .map_err(|error| AppError::Internal(error.into()))?
            .map_err(|_| AppError::Validation("The thumbnail is not a valid image".to_string()))?;
        store_rendered(state, &version, size, rendered).await?;
    }
    Ok(())
}
