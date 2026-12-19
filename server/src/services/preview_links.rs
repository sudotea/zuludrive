use std::sync::{Arc, OnceLock};

use anyhow::{Context, bail};
use data_encoding::BASE64URL_NOPAD;
use url::Url;

use crate::auth::secret_key::SecretKey;
use crate::clock::now_unix;
use crate::config::Config;
use crate::models::node::Node;

const SIGNING_PURPOSE: &str = "preview-link";
const SECONDS_PER_DAY: i64 = 86_400;
pub const PREVIEW_PATH_PREFIX: &str = "/preview/";

pub struct PreviewLinks {
    origin: String,
    host: String,
    app_origin: Option<String>,
    secret_key: Arc<SecretKey>,
}

pub struct PreviewGrant {
    pub file_id: String,
    pub version_id: String,
}

static PREVIEW_LINKS: OnceLock<PreviewLinks> = OnceLock::new();

fn origin_and_host(address: &str) -> anyhow::Result<(String, String)> {
    let parsed = Url::parse(address).with_context(|| format!("{address} is not a valid address"))?;
    let host = parsed.host_str().context("the address has no host name")?;
    let host_with_port = match parsed.port() {
        Some(port) => format!("{host}:{port}"),
        None => host.to_string(),
    };
    Ok((parsed.origin().ascii_serialization(), host_with_port.to_lowercase()))
}

pub fn configure(config: &Config, secret_key: Arc<SecretKey>) -> anyhow::Result<()> {
    let Some(address) = config.preview_origin.as_deref() else {
        return Ok(());
    };
    let (origin, host) = origin_and_host(address).context("invalid preview_origin")?;
    let app_origin = match config.public_url.as_deref() {
        Some(public_url) => {
            let (app_origin, app_host) = origin_and_host(public_url).context("invalid public_url")?;
            if app_host == host {
                bail!("preview_origin must be a different address than public_url");
            }
            Some(app_origin)
        }
        None => None,
    };
    let _ = PREVIEW_LINKS.set(PreviewLinks {
        origin,
        host,
        app_origin,
        secret_key,
    });
    Ok(())
}

pub fn active() -> Option<&'static PreviewLinks> {
    PREVIEW_LINKS.get()
}

pub fn url_for(node: &Node) -> Option<String> {
    let links = active()?;
    let version_id = node.current_version_id.as_deref().filter(|_| node.is_file())?;
    Some(links.url(&node.id, version_id, now_unix()))
}

fn expiry_after(now: i64) -> i64 {
    (now.div_euclid(SECONDS_PER_DAY) + 2) * SECONDS_PER_DAY
}

impl PreviewLinks {
    pub fn origin(&self) -> &str {
        &self.origin
    }

    pub fn host(&self) -> &str {
        &self.host
    }

    pub fn allowed_caller(&self) -> &str {
        self.app_origin.as_deref().unwrap_or("*")
    }

    fn token(&self, file_id: &str, version_id: &str, expires_at: i64) -> String {
        let message = format!("{file_id}.{version_id}.{expires_at}");
        let signature = BASE64URL_NOPAD.encode(&self.secret_key.sign(SIGNING_PURPOSE, message.as_bytes()));
        format!("{message}.{signature}")
    }

    fn url(&self, file_id: &str, version_id: &str, now: i64) -> String {
        format!(
            "{}{}{}",
            self.origin,
            PREVIEW_PATH_PREFIX,
            self.token(file_id, version_id, expiry_after(now))
        )
    }

    pub fn verify(&self, token: &str, now: i64) -> Option<PreviewGrant> {
        let (message, signature) = token.rsplit_once('.')?;
        let signature = BASE64URL_NOPAD.decode(signature.as_bytes()).ok()?;
        if !self.secret_key.verify_signature(SIGNING_PURPOSE, message.as_bytes(), &signature) {
            return None;
        }
        let mut parts = message.split('.');
        let file_id = parts.next()?;
        let version_id = parts.next()?;
        let expires_at: i64 = parts.next()?.parse().ok()?;
        if parts.next().is_some() || expires_at <= now {
            return None;
        }
        Some(PreviewGrant {
            file_id: file_id.to_string(),
            version_id: version_id.to_string(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn links() -> PreviewLinks {
        PreviewLinks {
            origin: "https://preview.example.com".to_string(),
            host: "preview.example.com".to_string(),
            app_origin: Some("https://drive.example.com".to_string()),
            secret_key: Arc::new(SecretKey::from_bytes(&[3u8; 32])),
        }
    }

    #[test]
    fn tokens_verify_until_they_expire() {
        let links = links();
        let now = 1_700_000_000;
        let url = links.url("file-1", "version-1", now);
        let token = url.strip_prefix("https://preview.example.com/preview/").unwrap();

        let grant = links.verify(token, now).unwrap();
        assert_eq!((grant.file_id.as_str(), grant.version_id.as_str()), ("file-1", "version-1"));
        assert!(links.verify(token, now + 3 * SECONDS_PER_DAY).is_none());
    }

    #[test]
    fn changed_tokens_are_refused() {
        let links = links();
        let token = links.token("file-1", "version-1", 2_000_000_000);
        let forged = token.replacen("file-1", "file-2", 1);
        assert!(links.verify(&forged, 1_700_000_000).is_none());
        assert!(links.verify("garbage", 1_700_000_000).is_none());
    }

    #[test]
    fn addresses_keep_their_port() {
        let (origin, host) = origin_and_host("http://LocalHost:5174/path").unwrap();
        assert_eq!(origin, "http://localhost:5174");
        assert_eq!(host, "localhost:5174");
    }
}
