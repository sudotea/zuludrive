use std::io::Cursor;

use image::codecs::jpeg::JpegEncoder;
use image::codecs::png::{CompressionType, FilterType, PngEncoder};
use image::ImageEncoder;
use sha2::{Digest, Sha256};
use tokio::io::AsyncReadExt;

use crate::hex::to_hex;
use crate::services::previews::image_thumbnail::decode_upright;
use crate::state::AppState;

const JPEG_MIME: &str = "image/jpeg";
const PNG_MIME: &str = "image/png";
const MAX_SOURCE_BYTES: u64 = 64 * 1024 * 1024;
const MIN_SAVING_PERCENT: usize = 5;
pub const MIN_QUALITY_PERCENT: u8 = 40;
pub const MAX_QUALITY_PERCENT: u8 = 95;

pub struct CompressedBlob {
    pub blob_id: String,
    pub size_bytes: u64,
    pub sha256: String,
}

pub fn is_compressible(mime: &str) -> bool {
    mime == JPEG_MIME || mime == PNG_MIME
}

pub fn recompress(source: &[u8], mime: &str, quality_percent: u8) -> anyhow::Result<Option<Vec<u8>>> {
    let image = decode_upright(source)?;
    let mut output = Vec::new();
    match mime {
        JPEG_MIME => {
            let quality = quality_percent.clamp(MIN_QUALITY_PERCENT, MAX_QUALITY_PERCENT);
            JpegEncoder::new_with_quality(&mut output, quality).encode_image(&image.to_rgb8())?;
        }
        PNG_MIME => {
            let encoder = PngEncoder::new_with_quality(Cursor::new(&mut output), CompressionType::Best, FilterType::Adaptive);
            encoder.write_image(image.as_bytes(), image.width(), image.height(), image.color().into())?;
        }
        _ => return Ok(None),
    }
    let is_worth_keeping = output.len() * 100 <= source.len() * (100 - MIN_SAVING_PERCENT);
    Ok(is_worth_keeping.then_some(output))
}

async fn read_blob(state: &AppState, blob_id: &str, size_bytes: u64) -> anyhow::Result<Vec<u8>> {
    let mut reader = state.blob_store.open(blob_id, None).await?;
    let mut bytes = Vec::with_capacity(size_bytes as usize);
    reader.read_to_end(&mut bytes).await?;
    Ok(bytes)
}

async fn store(state: &AppState, bytes: &[u8]) -> anyhow::Result<String> {
    let mut pending = state.blob_store.begin().await?;
    if let Err(error) = pending.write(bytes).await {
        state.blob_store.abort(pending).await;
        return Err(error);
    }
    state.blob_store.commit(pending).await
}

pub async fn compress_upload(state: &AppState, mime: &str, blob_id: &str, size_bytes: u64) -> Option<CompressedBlob> {
    let settings = state.settings();
    if !settings.compress_uploaded_images || !is_compressible(mime) || size_bytes > MAX_SOURCE_BYTES {
        return None;
    }

    let attempt = async {
        let source = read_blob(state, blob_id, size_bytes).await?;
        let mime_owned = mime.to_string();
        let quality = settings.image_quality_percent;
        let Some(compressed) =
            tokio::task::spawn_blocking(move || recompress(&source, &mime_owned, quality)).await??
        else {
            return Ok::<_, anyhow::Error>(None);
        };
        let new_blob_id = store(state, &compressed).await?;
        Ok(Some(CompressedBlob {
            blob_id: new_blob_id,
            size_bytes: compressed.len() as u64,
            sha256: to_hex(&Sha256::digest(&compressed)),
        }))
    };

    match attempt.await {
        Ok(Some(compressed)) => {
            if let Err(error) = state.blob_store.delete(blob_id).await {
                tracing::warn!(%error, "failed to remove the original of a compressed image");
            }
            Some(compressed)
        }
        Ok(None) => None,
        Err(error) => {
            tracing::warn!(%error, "image compression failed, keeping the original");
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{DynamicImage, ImageFormat, Rgb, RgbImage};

    fn noisy_jpeg() -> Vec<u8> {
        let image = RgbImage::from_fn(400, 300, |x, y| Rgb([(x * 7 % 255) as u8, (y * 13 % 255) as u8, ((x + y) % 255) as u8]));
        let mut bytes = Vec::new();
        JpegEncoder::new_with_quality(&mut bytes, 100)
            .encode_image(&DynamicImage::ImageRgb8(image))
            .unwrap();
        bytes
    }

    #[test]
    fn lower_quality_jpegs_get_smaller() {
        let source = noisy_jpeg();
        let compressed = recompress(&source, JPEG_MIME, 60).unwrap().expect("should be smaller");
        assert!(compressed.len() < source.len());
        assert_eq!(image::guess_format(&compressed).unwrap(), ImageFormat::Jpeg);
    }

    #[test]
    fn other_types_are_left_alone() {
        assert!(!is_compressible("video/mp4"));
        assert!(recompress(&noisy_jpeg(), "image/webp", 60).unwrap().is_none());
    }
}
