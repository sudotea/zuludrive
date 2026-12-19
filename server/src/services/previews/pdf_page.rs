use anyhow::{Context, anyhow, bail};
use hayro::hayro_interpret::InterpreterSettings;
use hayro::hayro_syntax::Pdf;
use hayro::vello_cpu::color::palette::css::WHITE;
use hayro::{PixmapSettings, RenderCache, RenderSettings, render};
use image::{DynamicImage, RgbaImage};

pub const PDF_MIME: &str = "application/pdf";
const TARGET_LONG_EDGE: f32 = 1600.0;
const MAX_SCALE: f32 = 4.0;

pub fn render_first_page(source: Vec<u8>) -> anyhow::Result<DynamicImage> {
    let pdf = Pdf::new(source).map_err(|error| anyhow!("could not open the PDF: {error}"))?;
    let page = pdf.pages().iter().next().context("the PDF has no pages")?;
    let (width, height) = page.render_dimensions();
    if width <= 0.0 || height <= 0.0 {
        bail!("the first page has no size");
    }
    let scale = (TARGET_LONG_EDGE / width.max(height)).min(MAX_SCALE);
    let cache = RenderCache::new();
    let pixmap_settings = PixmapSettings {
        x_scale: scale,
        y_scale: scale,
        bg_color: WHITE,
    };
    let pixmap = render(
        page,
        &cache,
        &InterpreterSettings::default(),
        &RenderSettings::default(),
        &pixmap_settings,
    );
    let pixels = RgbaImage::from_raw(
        u32::from(pixmap.width()),
        u32::from(pixmap.height()),
        pixmap.data_as_u8_slice().to_vec(),
    )
    .context("the rendered page has unexpected pixel data")?;
    Ok(DynamicImage::ImageRgb8(DynamicImage::ImageRgba8(pixels).to_rgb8()))
}
