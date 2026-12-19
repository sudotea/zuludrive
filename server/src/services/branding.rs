use axum::body::Bytes;
use futures_util::Stream;
use serde::Serialize;

use crate::clock::now_unix;
use crate::db::{Database, branding};
use crate::error::{AppError, AppResult};
use crate::http::body::read_limited;
use crate::services::previews::image_thumbnail;
use crate::services::profile::avatar::detect_image_mime;

const MAX_UPLOAD_BYTES: usize = 5 * 1024 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BrandingAsset {
    Logo,
    Favicon,
}

impl BrandingAsset {
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "logo" => Some(Self::Logo),
            "favicon" => Some(Self::Favicon),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Logo => "logo",
            Self::Favicon => "favicon",
        }
    }

    fn max_edge_pixels(self) -> u32 {
        match self {
            Self::Logo => 512,
            Self::Favicon => 128,
        }
    }
}

pub struct StoredAsset {
    pub mime: String,
    pub bytes: Vec<u8>,
    pub updated_at: i64,
}

#[derive(Debug, Default, Serialize, utoipa::ToSchema)]
pub struct AssetVersions {
    pub logo: Option<i64>,
    pub favicon: Option<i64>,
}

pub async fn versions(database: &Database) -> AppResult<AssetVersions> {
    let mut found = AssetVersions::default();
    for row in branding::versions(&database.reader).await? {
        match BrandingAsset::parse(&row.kind) {
            Some(BrandingAsset::Logo) => found.logo = Some(row.updated_at),
            Some(BrandingAsset::Favicon) => found.favicon = Some(row.updated_at),
            None => {}
        }
    }
    Ok(found)
}

pub async fn load(database: &Database, asset: BrandingAsset) -> AppResult<StoredAsset> {
    let row = branding::find(&database.reader, asset.as_str())
        .await?
        .ok_or(AppError::NotFound)?;
    Ok(StoredAsset {
        mime: row.mime,
        bytes: row.bytes,
        updated_at: row.updated_at,
    })
}

pub async fn replace<S, E>(database: &Database, asset: BrandingAsset, body: S) -> AppResult<()>
where
    S: Stream<Item = Result<Bytes, E>>,
    E: std::fmt::Display,
{
    let original = read_limited(body, MAX_UPLOAD_BYTES, "Images must be 5 MB or smaller").await?;
    if detect_image_mime(&original).is_none() {
        return Err(AppError::Validation("Use a PNG, JPEG, GIF or WebP image".to_string()));
    }
    let max_edge = asset.max_edge_pixels();
    let rendered = tokio::task::spawn_blocking(move || image_thumbnail::render(&original, max_edge))
        .await
        .map_err(|error| AppError::Internal(error.into()))?
        .map_err(|_| AppError::Validation("This image could not be read".to_string()))?;
    branding::put(&database.writer, asset.as_str(), rendered.mime, &rendered.bytes, now_unix()).await?;
    Ok(())
}

pub async fn remove(database: &Database, asset: BrandingAsset) -> AppResult<()> {
    branding::delete(&database.writer, asset.as_str()).await?;
    Ok(())
}
