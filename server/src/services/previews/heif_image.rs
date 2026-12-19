use anyhow::{Context, anyhow};
use image::{DynamicImage, RgbaImage};

const HEIF_MIMES: &[&str] = &[
    "image/heic",
    "image/heif",
    "image/heic-sequence",
    "image/heif-sequence",
    "image/avif",
    "image/avif-sequence",
];

pub fn supports(mime: &str) -> bool {
    HEIF_MIMES.contains(&mime)
}

pub fn candidate_mimes() -> &'static [&'static str] {
    HEIF_MIMES
}

pub fn decode(source: &[u8]) -> anyhow::Result<DynamicImage> {
    let decoded = heifer::decode(source).map_err(|error| anyhow!("could not decode the photo: {error}"))?;
    let width = u32::try_from(decoded.width).context("the photo is too wide")?;
    let height = u32::try_from(decoded.height).context("the photo is too tall")?;
    let pixels = RgbaImage::from_raw(width, height, decoded.to_rgba8()).context("the photo has unexpected pixel data")?;
    let image = DynamicImage::ImageRgba8(pixels);
    Ok(if decoded.has_alpha {
        image
    } else {
        DynamicImage::ImageRgb8(image.to_rgb8())
    })
}
