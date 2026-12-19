use std::path::Path;
use std::process::Stdio;
use std::time::Duration;

use anyhow::{Context, bail};
use serde::Serialize;
use tokio::process::Command;

use crate::models::settings::MediaQuality;

const DETECT_TIMEOUT: Duration = Duration::from_secs(10);
const ENCODE_THREADS: &str = "2";
const MAX_ERROR_CHARACTERS: usize = 400;

#[derive(Debug, Clone, Serialize, utoipa::ToSchema)]
pub struct FfmpegInfo {
    pub version: String,
    pub has_x264: bool,
    pub has_mp3: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MediaKind {
    Video,
    Audio,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EncodePlan {
    pub kind: MediaKind,
    pub arguments: Vec<String>,
}

struct QualityLevels {
    video_crf: &'static str,
    video_audio_bitrate: &'static str,
    mp3_bitrate: &'static str,
    aac_bitrate: &'static str,
}

fn levels(quality: MediaQuality) -> QualityLevels {
    match quality {
        MediaQuality::High => QualityLevels {
            video_crf: "20",
            video_audio_bitrate: "192k",
            mp3_bitrate: "256k",
            aac_bitrate: "192k",
        },
        MediaQuality::Balanced => QualityLevels {
            video_crf: "24",
            video_audio_bitrate: "128k",
            mp3_bitrate: "192k",
            aac_bitrate: "160k",
        },
        MediaQuality::Small => QualityLevels {
            video_crf: "28",
            video_audio_bitrate: "96k",
            mp3_bitrate: "128k",
            aac_bitrate: "112k",
        },
    }
}

fn extension_of(file_name: &str) -> String {
    Path::new(file_name)
        .extension()
        .and_then(|extension| extension.to_str())
        .unwrap_or_default()
        .to_lowercase()
}

fn strings(values: &[&str]) -> Vec<String> {
    values.iter().map(|value| value.to_string()).collect()
}

fn video_arguments(levels: &QualityLevels, muxer: &str) -> Vec<String> {
    strings(&[
        "-map", "0:v:0", "-map", "0:a?", "-c:v", "libx264", "-preset", "medium", "-crf", levels.video_crf,
        "-pix_fmt", "yuv420p", "-c:a", "aac", "-b:a", levels.video_audio_bitrate, "-map_metadata", "0",
        "-movflags", "+faststart", "-f", muxer,
    ])
}

fn audio_arguments(codec: &str, bitrate: &str, muxer: &str) -> Vec<String> {
    let mut arguments = strings(&[
        "-map", "0:a:0", "-map", "0:v?", "-c:v", "copy", "-c:a", codec, "-b:a", bitrate, "-map_metadata", "0",
    ]);
    if muxer == "mp3" {
        arguments.extend(strings(&["-id3v2_version", "3"]));
    }
    arguments.extend(strings(&["-f", muxer]));
    arguments
}

pub fn plan_for(file_name: &str, quality: MediaQuality, info: &FfmpegInfo) -> Option<EncodePlan> {
    let levels = levels(quality);
    let (kind, arguments) = match extension_of(file_name).as_str() {
        "mp4" | "m4v" if info.has_x264 => (MediaKind::Video, video_arguments(&levels, "mp4")),
        "mov" if info.has_x264 => (MediaKind::Video, video_arguments(&levels, "mov")),
        "mp3" if info.has_mp3 => (MediaKind::Audio, audio_arguments("libmp3lame", levels.mp3_bitrate, "mp3")),
        "m4a" => (MediaKind::Audio, audio_arguments("aac", levels.aac_bitrate, "mp4")),
        _ => return None,
    };
    Some(EncodePlan { kind, arguments })
}

async fn run_with_timeout(ffmpeg_path: &str, arguments: &[&str]) -> anyhow::Result<String> {
    let output = tokio::time::timeout(
        DETECT_TIMEOUT,
        Command::new(ffmpeg_path)
            .args(arguments)
            .stdin(Stdio::null())
            .kill_on_drop(true)
            .output(),
    )
    .await
    .context("ffmpeg did not answer in time")??;
    if !output.status.success() {
        bail!("ffmpeg exited with {}", output.status);
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

fn has_encoder(encoder_list: &str, name: &str) -> bool {
    encoder_list
        .lines()
        .any(|line| line.split_whitespace().nth(1) == Some(name))
}

pub async fn detect(ffmpeg_path: &str) -> Option<FfmpegInfo> {
    let version_text = run_with_timeout(ffmpeg_path, &["-hide_banner", "-version"]).await.ok()?;
    let version = version_text.lines().next().unwrap_or("ffmpeg").trim().to_string();
    let encoder_list = run_with_timeout(ffmpeg_path, &["-hide_banner", "-encoders"]).await.unwrap_or_default();
    Some(FfmpegInfo {
        version,
        has_x264: has_encoder(&encoder_list, "libx264"),
        has_mp3: has_encoder(&encoder_list, "libmp3lame"),
    })
}

pub async fn encode(ffmpeg_path: &str, plan: &EncodePlan, input: &Path, output: &Path, timeout: Duration) -> anyhow::Result<()> {
    let mut command = Command::new(ffmpeg_path);
    command
        .args(["-hide_banner", "-nostdin", "-loglevel", "error", "-y", "-threads", ENCODE_THREADS, "-i"])
        .arg(input)
        .args(&plan.arguments)
        .arg(output)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .kill_on_drop(true);

    let finished = tokio::time::timeout(timeout, command.output())
        .await
        .context("ffmpeg took too long and was stopped")??;
    if !finished.status.success() {
        let error_text = String::from_utf8_lossy(&finished.stderr);
        let short_error: String = error_text.trim().chars().take(MAX_ERROR_CHARACTERS).collect();
        bail!("ffmpeg failed ({}): {short_error}", finished.status);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn full_ffmpeg() -> FfmpegInfo {
        FfmpegInfo {
            version: "ffmpeg version 7.1".to_string(),
            has_x264: true,
            has_mp3: true,
        }
    }

    #[test]
    fn supported_formats_get_a_plan() {
        let info = full_ffmpeg();
        assert_eq!(plan_for("Holiday.MP4", MediaQuality::Balanced, &info).unwrap().kind, MediaKind::Video);
        assert_eq!(plan_for("clip.mov", MediaQuality::Balanced, &info).unwrap().kind, MediaKind::Video);
        assert_eq!(plan_for("song.mp3", MediaQuality::Balanced, &info).unwrap().kind, MediaKind::Audio);
        assert_eq!(plan_for("memo.m4a", MediaQuality::Balanced, &info).unwrap().kind, MediaKind::Audio);
    }

    #[test]
    fn lossless_and_unknown_formats_are_left_alone() {
        let info = full_ffmpeg();
        for name in ["master.wav", "album.flac", "movie.mkv", "notes.txt", "no-extension"] {
            assert!(plan_for(name, MediaQuality::Balanced, &info).is_none(), "{name} should not be compressed");
        }
    }

    #[test]
    fn missing_encoders_skip_those_formats() {
        let info = FfmpegInfo {
            version: "ffmpeg".to_string(),
            has_x264: false,
            has_mp3: false,
        };
        assert!(plan_for("clip.mp4", MediaQuality::Balanced, &info).is_none());
        assert!(plan_for("song.mp3", MediaQuality::Balanced, &info).is_none());
        assert!(plan_for("memo.m4a", MediaQuality::Balanced, &info).is_some());
    }

    #[test]
    fn quality_changes_the_settings_and_the_container_is_kept() {
        let info = full_ffmpeg();
        let small = plan_for("clip.mov", MediaQuality::Small, &info).unwrap().arguments;
        let high = plan_for("clip.mov", MediaQuality::High, &info).unwrap().arguments;
        assert!(small.windows(2).any(|pair| pair == ["-crf", "28"]));
        assert!(high.windows(2).any(|pair| pair == ["-crf", "20"]));
        assert!(small.ends_with(&["-f".to_string(), "mov".to_string()]));
    }

    #[test]
    fn encoder_names_are_found_in_the_list() {
        let list = " V....D libx264              libx264 H.264\n A....D libmp3lame           libmp3lame MP3\n A....D aac                  AAC";
        assert!(has_encoder(list, "libx264"));
        assert!(has_encoder(list, "libmp3lame"));
        assert!(!has_encoder(list, "libx265"));
    }
}
