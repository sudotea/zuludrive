use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Duration;

use anyhow::{Context, bail};
use tokio::process::Command;

const DETECT_TIMEOUT: Duration = Duration::from_secs(20);
const CONVERT_TIMEOUT: Duration = Duration::from_secs(120);
const MAX_ERROR_CHARACTERS: usize = 300;

pub const OFFICE_TYPES: &[(&str, &str)] = &[
    ("application/msword", "doc"),
    ("application/vnd.openxmlformats-officedocument.wordprocessingml.document", "docx"),
    ("application/vnd.oasis.opendocument.text", "odt"),
    ("application/rtf", "rtf"),
    ("text/rtf", "rtf"),
    ("application/vnd.ms-excel", "xls"),
    ("application/vnd.openxmlformats-officedocument.spreadsheetml.sheet", "xlsx"),
    ("application/vnd.oasis.opendocument.spreadsheet", "ods"),
    ("application/vnd.ms-powerpoint", "ppt"),
    ("application/vnd.openxmlformats-officedocument.presentationml.presentation", "pptx"),
    ("application/vnd.oasis.opendocument.presentation", "odp"),
];

pub fn extension_for(mime: &str) -> Option<&'static str> {
    OFFICE_TYPES.iter().find(|(known, _)| *known == mime).map(|(_, extension)| *extension)
}

pub async fn detect(program: &str) -> Option<String> {
    let mut command = Command::new(program);
    command
        .args(["--headless", "--version"])
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .kill_on_drop(true);
    let output = tokio::time::timeout(DETECT_TIMEOUT, command.output()).await.ok()?.ok()?;
    if !output.status.success() {
        return None;
    }
    let version = String::from_utf8_lossy(&output.stdout).lines().next()?.trim().to_string();
    (!version.is_empty()).then_some(version)
}

fn file_url(path: &Path) -> String {
    format!("file://{}", path.display())
}

pub async fn convert_to_pdf(program: &str, input: &Path, work_dir: &Path) -> anyhow::Result<PathBuf> {
    let profile_dir = work_dir.join("profile");
    let mut command = Command::new(program);
    command
        .arg("--headless")
        .arg("--norestore")
        .arg("--nolockcheck")
        .arg(format!("-env:UserInstallation={}", file_url(&profile_dir)))
        .args(["--convert-to", "pdf", "--outdir"])
        .arg(work_dir)
        .arg(input)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .kill_on_drop(true);

    let finished = tokio::time::timeout(CONVERT_TIMEOUT, command.output())
        .await
        .context("LibreOffice took too long and was stopped")??;
    if !finished.status.success() {
        let error_text = String::from_utf8_lossy(&finished.stderr);
        let short_error: String = error_text.trim().chars().take(MAX_ERROR_CHARACTERS).collect();
        bail!("LibreOffice failed ({}): {short_error}", finished.status);
    }

    let stem = input.file_stem().context("the input file has no name")?;
    let output = work_dir.join(stem).with_extension("pdf");
    if !tokio::fs::try_exists(&output).await.unwrap_or(false) {
        bail!("LibreOffice did not produce a PDF");
    }
    Ok(output)
}
