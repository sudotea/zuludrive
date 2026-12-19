use std::path::Path;
use std::process::Stdio;
use std::time::Duration;

use anyhow::{Context, bail};
use tokio::process::Command;

const CAPTURE_TIMEOUT: Duration = Duration::from_secs(60);
const SEEK_POSITIONS: &[&str] = &["1", "0"];
const FRAME_FILTER: &str = "thumbnail=30,scale='min(1600,iw)':-2";

async fn capture_at(ffmpeg: &str, input: &Path, output: &Path, seek: &str) -> anyhow::Result<()> {
    let mut command = Command::new(ffmpeg);
    command
        .args(["-hide_banner", "-nostdin", "-loglevel", "error", "-y", "-ss", seek, "-i"])
        .arg(input)
        .args(["-frames:v", "1", "-vf", FRAME_FILTER, "-f", "image2", "-c:v", "png"])
        .arg(output)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .kill_on_drop(true);
    let status = tokio::time::timeout(CAPTURE_TIMEOUT, command.status())
        .await
        .context("ffmpeg took too long to read the video")??;
    if !status.success() {
        bail!("ffmpeg could not read the video ({status})");
    }
    Ok(())
}

pub async fn capture(ffmpeg: &str, input: &Path, output: &Path) -> anyhow::Result<Vec<u8>> {
    for seek in SEEK_POSITIONS {
        capture_at(ffmpeg, input, output, seek).await?;
        if let Ok(frame) = tokio::fs::read(output).await {
            if !frame.is_empty() {
                return Ok(frame);
            }
        }
    }
    bail!("the video has no frames")
}
