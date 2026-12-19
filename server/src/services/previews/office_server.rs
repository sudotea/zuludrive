use std::time::Duration;

use anyhow::{Context, bail};
use reqwest::multipart::{Form, Part};

const CONVERT_TIMEOUT: Duration = Duration::from_secs(120);
const CONVERT_PATH: &str = "/cool/convert-to/pdf";

pub fn convert_url(server_url: &str) -> String {
    format!("{}{CONVERT_PATH}", server_url.trim_end_matches('/'))
}

pub async fn convert_to_pdf(server_url: &str, extension: &str, document: Vec<u8>) -> anyhow::Result<Vec<u8>> {
    let client = reqwest::Client::builder().timeout(CONVERT_TIMEOUT).build()?;
    let part = Part::bytes(document).file_name(format!("document.{extension}"));
    let response = client
        .post(convert_url(server_url))
        .multipart(Form::new().part("data", part))
        .send()
        .await
        .context("could not reach the office server")?;
    let status = response.status();
    if !status.is_success() {
        bail!("the office server could not convert the file ({status})");
    }
    let pdf = response.bytes().await?.to_vec();
    if !pdf.starts_with(b"%PDF") {
        bail!("the office server did not return a PDF");
    }
    Ok(pdf)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn conversion_address_ignores_trailing_slashes() {
        assert_eq!(convert_url("http://localhost:9980/"), "http://localhost:9980/cool/convert-to/pdf");
        assert_eq!(convert_url("https://office.example.com"), "https://office.example.com/cool/convert-to/pdf");
    }
}
