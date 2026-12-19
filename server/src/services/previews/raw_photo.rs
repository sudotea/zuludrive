use anyhow::anyhow;
use image::DynamicImage;
use image::metadata::Orientation;

use crate::services::previews::{image_thumbnail, tiff_directory};

const RAW_MIMES: &[&str] = &[
    "image/x-adobe-dng",
    "image/x-canon-cr2",
    "image/x-canon-cr3",
    "image/x-fuji-raf",
    "image/x-nikon-nef",
    "image/x-nikon-nrw",
    "image/x-olympus-orf",
    "image/x-panasonic-rw2",
    "image/x-pentax-pef",
    "image/x-sony-arw",
    "image/x-sony-sr2",
];

const MAX_DECODE_ATTEMPTS: usize = 4;
const JPEG_START: &[u8] = &[0xFF, 0xD8, 0xFF];

const FUJIFILM_MAGIC: &[u8] = b"FUJIFILMCCD-RAW";
const FUJIFILM_JPEG_OFFSET_POSITION: usize = 84;

const CANON_CR3_BRAND: &[u8] = b"ftypcrx ";
const CANON_PREVIEW_BOX: &[u8] = b"PRVW";
const CANON_PREVIEW_SEARCH_BYTES: usize = 8 * 1024 * 1024;
const CANON_JPEG_SEARCH_BYTES: usize = 64;

#[derive(Default)]
struct EmbeddedPreviews<'a> {
    images: Vec<&'a [u8]>,
    orientation: Option<u16>,
}

pub fn supports(mime: &str) -> bool {
    RAW_MIMES.contains(&mime)
}

pub fn candidate_mimes() -> &'static [&'static str] {
    RAW_MIMES
}

pub fn decode(source: &[u8]) -> anyhow::Result<DynamicImage> {
    let previews = find_previews(source);
    let mut last_error = anyhow!("the RAW photo has no preview image inside it");

    for preview in previews.images.iter().take(MAX_DECODE_ATTEMPTS) {
        match image_thumbnail::decode_with_orientation(preview) {
            Ok((mut image, own_orientation)) => {
                image.apply_orientation(pick_orientation(own_orientation, previews.orientation));
                return Ok(image);
            }
            Err(error) => last_error = error,
        }
    }
    Err(last_error)
}

fn pick_orientation(own_orientation: Orientation, raw_orientation: Option<u16>) -> Orientation {
    if own_orientation != Orientation::NoTransforms {
        return own_orientation;
    }
    raw_orientation
        .and_then(|value| u8::try_from(value).ok())
        .and_then(Orientation::from_exif)
        .unwrap_or(own_orientation)
}

fn find_previews(source: &[u8]) -> EmbeddedPreviews<'_> {
    let mut previews = if source.starts_with(FUJIFILM_MAGIC) {
        fujifilm_previews(source)
    } else if source.get(4..12) == Some(CANON_CR3_BRAND) {
        canon_cr3_previews(source)
    } else {
        tiff_previews(source)
    };
    previews.images.retain(|image| image.starts_with(JPEG_START));
    previews.images.sort_by_key(|image| std::cmp::Reverse(image.len()));
    previews
}

fn tiff_previews(source: &[u8]) -> EmbeddedPreviews<'_> {
    let Some(scan) = tiff_directory::scan(source) else {
        return EmbeddedPreviews::default();
    };
    EmbeddedPreviews {
        images: scan
            .images
            .iter()
            .filter_map(|image| source.get(image.offset..image.offset + image.length))
            .collect(),
        orientation: scan.orientation,
    }
}

fn fujifilm_previews(source: &[u8]) -> EmbeddedPreviews<'_> {
    let read_u32 = |position: usize| -> Option<usize> {
        let quad: [u8; 4] = source.get(position..position + 4)?.try_into().ok()?;
        Some(u32::from_be_bytes(quad) as usize)
    };
    let image = read_u32(FUJIFILM_JPEG_OFFSET_POSITION).zip(read_u32(FUJIFILM_JPEG_OFFSET_POSITION + 4)).and_then(
        |(offset, length)| source.get(offset..offset.checked_add(length)?),
    );
    EmbeddedPreviews {
        images: image.into_iter().collect(),
        orientation: None,
    }
}

fn canon_cr3_previews(source: &[u8]) -> EmbeddedPreviews<'_> {
    EmbeddedPreviews {
        images: canon_cr3_preview(source).into_iter().collect(),
        orientation: None,
    }
}

fn canon_cr3_preview(source: &[u8]) -> Option<&[u8]> {
    let search_area = &source[..source.len().min(CANON_PREVIEW_SEARCH_BYTES)];
    let type_position = find(search_area, CANON_PREVIEW_BOX)?;
    let box_start = type_position.checked_sub(4)?;
    let box_size_bytes: [u8; 4] = source.get(box_start..type_position)?.try_into().ok()?;
    let box_end = box_start.checked_add(u32::from_be_bytes(box_size_bytes) as usize)?;

    let jpeg_search_end = source.len().min(type_position + CANON_JPEG_SEARCH_BYTES);
    let jpeg_start = type_position + find(source.get(type_position..jpeg_search_end)?, JPEG_START)?;
    source.get(jpeg_start..box_end.min(source.len()))
}

fn find(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack.windows(needle.len()).position(|window| window == needle)
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{ImageFormat, Rgb, RgbImage};
    use std::io::Cursor;

    fn jpeg(width: u32, height: u32) -> Vec<u8> {
        let mut bytes = Vec::new();
        DynamicImage::ImageRgb8(RgbImage::from_pixel(width, height, Rgb([200, 100, 50])))
            .write_to(&mut Cursor::new(&mut bytes), ImageFormat::Jpeg)
            .unwrap();
        bytes
    }

    #[test]
    fn reads_the_preview_from_a_fujifilm_file() {
        let preview = jpeg(40, 20);
        let mut file = FUJIFILM_MAGIC.to_vec();
        file.resize(100, 0);
        file[FUJIFILM_JPEG_OFFSET_POSITION..FUJIFILM_JPEG_OFFSET_POSITION + 4].copy_from_slice(&100u32.to_be_bytes());
        file[FUJIFILM_JPEG_OFFSET_POSITION + 4..FUJIFILM_JPEG_OFFSET_POSITION + 8]
            .copy_from_slice(&(preview.len() as u32).to_be_bytes());
        file.extend_from_slice(&preview);

        let image = decode(&file).unwrap();
        assert_eq!((image.width(), image.height()), (40, 20));
    }

    #[test]
    fn reads_the_preview_from_a_canon_cr3_file() {
        let preview = jpeg(30, 10);
        let mut file = vec![0, 0, 0, 24];
        file.extend_from_slice(CANON_CR3_BRAND);
        file.resize(24, 0);
        let box_size = (8 + 16 + preview.len()) as u32;
        file.extend_from_slice(&box_size.to_be_bytes());
        file.extend_from_slice(CANON_PREVIEW_BOX);
        file.extend_from_slice(&[0; 16]);
        file.extend_from_slice(&preview);

        let image = decode(&file).unwrap();
        assert_eq!((image.width(), image.height()), (30, 10));
    }

    #[test]
    fn raw_orientation_applies_when_the_preview_has_none() {
        assert_eq!(pick_orientation(Orientation::NoTransforms, Some(6)), Orientation::Rotate90);
        assert_eq!(pick_orientation(Orientation::Rotate180, Some(6)), Orientation::Rotate180);
        assert_eq!(pick_orientation(Orientation::NoTransforms, None), Orientation::NoTransforms);
    }

    #[test]
    fn files_without_a_preview_are_an_error() {
        assert!(decode(b"II\x2A\x00\x08\x00\x00\x00\x00\x00\x00\x00\x00\x00").is_err());
        assert!(decode(b"random bytes").is_err());
        assert!(decode(b"").is_err());
    }
}
