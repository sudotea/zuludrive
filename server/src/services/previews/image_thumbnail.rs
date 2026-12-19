use std::io::Cursor;

use image::codecs::jpeg::JpegEncoder;
use image::metadata::Orientation;
use image::{DynamicImage, ImageDecoder, ImageFormat, ImageReader, Limits};

const SUPPORTED_MIMES: &[&str] = &[
    "image/jpeg",
    "image/png",
    "image/gif",
    "image/webp",
    "image/bmp",
    "image/tiff",
];
const MAX_DECODE_BYTES: u64 = 256 * 1024 * 1024;
const MAX_IMAGE_EDGE: u32 = 20_000;
const JPEG_QUALITY: u8 = 82;

pub struct RenderedImage {
    pub bytes: Vec<u8>,
    pub mime: &'static str,
    pub width: u32,
    pub height: u32,
}

pub fn supports(mime: &str) -> bool {
    SUPPORTED_MIMES.contains(&mime)
}

pub fn decode_with_orientation(source: &[u8]) -> anyhow::Result<(DynamicImage, Orientation)> {
    let mut limits = Limits::default();
    limits.max_alloc = Some(MAX_DECODE_BYTES);
    limits.max_image_width = Some(MAX_IMAGE_EDGE);
    limits.max_image_height = Some(MAX_IMAGE_EDGE);

    let mut reader = ImageReader::new(Cursor::new(source)).with_guessed_format()?;
    reader.limits(limits);
    let mut decoder = reader.into_decoder()?;
    let orientation = decoder.orientation()?;
    let image = DynamicImage::from_decoder(decoder)?;
    Ok((image, orientation))
}

pub fn decode_upright(source: &[u8]) -> anyhow::Result<DynamicImage> {
    let (mut image, orientation) = decode_with_orientation(source)?;
    image.apply_orientation(orientation);
    Ok(image)
}

pub fn render(source: &[u8], max_edge: u32) -> anyhow::Result<RenderedImage> {
    encode(&decode_upright(source)?, max_edge)
}

pub fn candidate_mimes() -> &'static [&'static str] {
    SUPPORTED_MIMES
}

pub fn encode(original: &DynamicImage, max_edge: u32) -> anyhow::Result<RenderedImage> {
    let image = if original.width() > max_edge || original.height() > max_edge {
        original.thumbnail(max_edge, max_edge)
    } else {
        original.clone()
    };

    let mut bytes = Vec::new();
    let mime = if image.color().has_alpha() {
        image.write_to(&mut Cursor::new(&mut bytes), ImageFormat::Png)?;
        "image/png"
    } else {
        let rgb = image.to_rgb8();
        JpegEncoder::new_with_quality(&mut bytes, JPEG_QUALITY).encode_image(&rgb)?;
        "image/jpeg"
    };

    Ok(RenderedImage {
        bytes,
        mime,
        width: image.width(),
        height: image.height(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{Rgb, RgbImage, Rgba, RgbaImage};

    fn encode_png(image: DynamicImage) -> Vec<u8> {
        let mut bytes = Vec::new();
        image.write_to(&mut Cursor::new(&mut bytes), ImageFormat::Png).unwrap();
        bytes
    }

    #[test]
    fn large_opaque_images_shrink_to_jpeg() {
        let source = encode_png(DynamicImage::ImageRgb8(RgbImage::from_pixel(2000, 1000, Rgb([10, 20, 30]))));
        let rendered = render(&source, 320).unwrap();

        assert_eq!((rendered.width, rendered.height), (320, 160));
        assert_eq!(rendered.mime, "image/jpeg");
    }

    #[test]
    fn transparent_images_stay_png_and_small_images_keep_their_size() {
        let source = encode_png(DynamicImage::ImageRgba8(RgbaImage::from_pixel(40, 30, Rgba([0, 0, 0, 0]))));
        let rendered = render(&source, 320).unwrap();

        assert_eq!((rendered.width, rendered.height), (40, 30));
        assert_eq!(rendered.mime, "image/png");
    }

    #[test]
    fn broken_data_is_an_error() {
        assert!(render(b"not an image", 320).is_err());
    }
}
