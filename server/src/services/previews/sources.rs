use std::path::{Path, PathBuf};

use anyhow::{Context, anyhow};
use image::DynamicImage;
use tokio::io::AsyncReadExt;

use crate::ids::new_id;
use crate::models::settings::ServerSettings;
use crate::models::version::FileVersion;
use crate::services::previews::{audio_cover, heif_image, image_thumbnail, libreoffice, office_server, pdf_page, raw_photo, video_frame};
use crate::wopi;
use crate::state::AppState;

const BYTES_PER_MEGABYTE: i64 = 1024 * 1024;
const PREVIEW_TEMP_FOLDER: &str = "previews";
const VIDEO_MIME_PREFIX: &str = "video/";
const AUDIO_MIME_PREFIX: &str = "audio/";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RenderSource {
    Photo,
    Heif,
    Raw,
    AudioCover,
    Pdf,
    Video,
    Office,
}

pub struct AvailableTools {
    pub has_ffmpeg: bool,
    pub has_libreoffice: bool,
    pub office_server_url: Option<String>,
}

impl AvailableTools {
    pub fn of(state: &AppState) -> Self {
        Self {
            has_ffmpeg: state.media_tools.ffmpeg().is_some(),
            has_libreoffice: state.media_tools.libreoffice().is_some(),
            office_server_url: wopi::server_url(state),
        }
    }

    pub fn can_convert_office(&self) -> bool {
        self.has_libreoffice || self.office_server_url.is_some()
    }
}

pub fn size_limit_bytes(settings: &ServerSettings) -> i64 {
    settings.max_preview_source_megabytes.saturating_mul(BYTES_PER_MEGABYTE)
}

pub fn detect(settings: &ServerSettings, tools: &AvailableTools, mime: &str) -> Option<RenderSource> {
    if !settings.previews_enabled {
        return None;
    }
    let types = settings.preview_types;
    if types.photos && image_thumbnail::supports(mime) {
        Some(RenderSource::Photo)
    } else if types.heif && heif_image::supports(mime) {
        Some(RenderSource::Heif)
    } else if types.raw && raw_photo::supports(mime) {
        Some(RenderSource::Raw)
    } else if types.audio_covers && audio_cover::supports(mime) {
        Some(RenderSource::AudioCover)
    } else if types.pdf && mime == pdf_page::PDF_MIME {
        Some(RenderSource::Pdf)
    } else if types.video && tools.has_ffmpeg && mime.starts_with(VIDEO_MIME_PREFIX) {
        Some(RenderSource::Video)
    } else if types.office && tools.can_convert_office() && libreoffice::extension_for(mime).is_some() {
        Some(RenderSource::Office)
    } else {
        None
    }
}

pub fn detect_for_version(state: &AppState, version: &FileVersion) -> Option<RenderSource> {
    let settings = state.settings();
    if version.size_bytes > size_limit_bytes(&settings) {
        return None;
    }
    detect(&settings, &AvailableTools::of(state), version.mime.as_deref().unwrap_or_default())
}

pub struct CandidateTypes {
    pub mimes: Vec<&'static str>,
    pub mime_prefixes: Vec<&'static str>,
}

pub fn candidate_types(settings: &ServerSettings, tools: &AvailableTools) -> CandidateTypes {
    let types = settings.preview_types;
    let mut mimes = Vec::new();
    let mut mime_prefixes = Vec::new();
    if !settings.previews_enabled {
        return CandidateTypes { mimes, mime_prefixes };
    }
    if types.photos {
        mimes.extend_from_slice(image_thumbnail::candidate_mimes());
    }
    if types.heif {
        mimes.extend_from_slice(heif_image::candidate_mimes());
    }
    if types.raw {
        mimes.extend_from_slice(raw_photo::candidate_mimes());
    }
    if types.pdf {
        mimes.push(pdf_page::PDF_MIME);
    }
    if types.office && tools.can_convert_office() {
        mimes.extend(libreoffice::OFFICE_TYPES.iter().map(|(mime, _)| *mime));
    }
    if types.audio_covers {
        mime_prefixes.push(AUDIO_MIME_PREFIX);
    }
    if types.video && tools.has_ffmpeg {
        mime_prefixes.push(VIDEO_MIME_PREFIX);
    }
    CandidateTypes { mimes, mime_prefixes }
}

struct WorkFolder {
    path: PathBuf,
}

impl WorkFolder {
    async fn create(state: &AppState) -> anyhow::Result<Self> {
        let path = state.config.temp_dir().join(PREVIEW_TEMP_FOLDER).join(new_id());
        tokio::fs::create_dir_all(&path).await?;
        Ok(Self { path })
    }
}

impl Drop for WorkFolder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.path);
    }
}

async fn read_source(state: &AppState, version: &FileVersion) -> anyhow::Result<Vec<u8>> {
    let mut reader = state.blob_store.open(&version.blob_id, None).await?;
    let mut bytes = Vec::with_capacity(version.size_bytes.max(0) as usize);
    reader.read_to_end(&mut bytes).await?;
    Ok(bytes)
}

async fn copy_source(state: &AppState, version: &FileVersion, destination: &Path) -> anyhow::Result<()> {
    let mut reader = state.blob_store.open(&version.blob_id, None).await?;
    let mut file = tokio::fs::File::create(destination).await?;
    tokio::io::copy(&mut reader, &mut file).await?;
    Ok(())
}

async fn blocking<T: Send + 'static>(work: impl FnOnce() -> anyhow::Result<T> + Send + 'static) -> anyhow::Result<T> {
    tokio::task::spawn_blocking(work)
        .await
        .map_err(|_| anyhow!("the preview renderer stopped unexpectedly"))?
}

async fn video_image(state: &AppState, version: &FileVersion) -> anyhow::Result<DynamicImage> {
    state.media_tools.ffmpeg().context("ffmpeg is not available")?;
    let folder = WorkFolder::create(state).await?;
    let input = folder.path.join("video");
    copy_source(state, version, &input).await?;
    let frame = video_frame::capture(&state.config.ffmpeg_path, &input, &folder.path.join("frame.png")).await?;
    blocking(move || image_thumbnail::decode_upright(&frame)).await
}

async fn office_image(state: &AppState, version: &FileVersion) -> anyhow::Result<DynamicImage> {
    let mime = version.mime.as_deref().unwrap_or_default();
    let extension = libreoffice::extension_for(mime).context("not an office file")?;
    let tools = AvailableTools::of(state);
    let pdf = if tools.has_libreoffice {
        let folder = WorkFolder::create(state).await?;
        let input = folder.path.join(format!("document.{extension}"));
        copy_source(state, version, &input).await?;
        let pdf_path = libreoffice::convert_to_pdf(&state.config.libreoffice_path, &input, &folder.path).await?;
        tokio::fs::read(&pdf_path).await?
    } else {
        let server_url = tools.office_server_url.context("no office converter is available")?;
        office_server::convert_to_pdf(&server_url, extension, read_source(state, version).await?).await?
    };
    blocking(move || pdf_page::render_first_page(pdf)).await
}

pub async fn base_image(state: &AppState, source: RenderSource, version: &FileVersion) -> anyhow::Result<DynamicImage> {
    match source {
        RenderSource::Video => video_image(state, version).await,
        RenderSource::Office => office_image(state, version).await,
        RenderSource::Photo => {
            let bytes = read_source(state, version).await?;
            blocking(move || image_thumbnail::decode_upright(&bytes)).await
        }
        RenderSource::Heif => {
            let bytes = read_source(state, version).await?;
            blocking(move || heif_image::decode(&bytes)).await
        }
        RenderSource::Raw => {
            let bytes = read_source(state, version).await?;
            blocking(move || raw_photo::decode(&bytes)).await
        }
        RenderSource::AudioCover => {
            let bytes = read_source(state, version).await?;
            blocking(move || image_thumbnail::decode_upright(&audio_cover::extract(&bytes)?)).await
        }
        RenderSource::Pdf => {
            let bytes = read_source(state, version).await?;
            blocking(move || pdf_page::render_first_page(bytes)).await
        }
    }
}
