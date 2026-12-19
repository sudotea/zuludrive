use std::path::Path;

use anyhow::{Context, bail};
use rand::RngCore;
use russh::keys::ssh_key::LineEnding;
use russh::keys::ssh_key::private::Ed25519Keypair;
use russh::keys::{HashAlg, PrivateKey, PublicKey};

const ED25519_SEED_BYTES: usize = 32;

pub struct ParsedPublicKey {
    pub openssh: String,
    pub fingerprint: String,
}

pub fn fingerprint(public_key: &PublicKey) -> String {
    public_key.fingerprint(HashAlg::default()).to_string()
}

pub fn parse_public_key(text: &str) -> anyhow::Result<ParsedPublicKey> {
    let trimmed = text.trim();
    if trimmed.is_empty() || trimmed.contains('\n') {
        bail!("Paste a single public key line, such as the contents of id_ed25519.pub");
    }
    let public_key = PublicKey::from_openssh(trimmed).context("This is not a valid SSH public key")?;
    let openssh = public_key.to_openssh().context("This SSH public key could not be read")?;
    Ok(ParsedPublicKey {
        fingerprint: fingerprint(&public_key),
        openssh,
    })
}

fn new_ed25519_key() -> PrivateKey {
    let mut seed = [0u8; ED25519_SEED_BYTES];
    rand::rng().fill_bytes(&mut seed);
    PrivateKey::from(Ed25519Keypair::from_seed(&seed))
}

pub async fn load_or_create_host_key(path: &Path) -> anyhow::Result<PrivateKey> {
    match tokio::fs::read_to_string(path).await {
        Ok(contents) => PrivateKey::from_openssh(contents.as_bytes()).context("the SSH host key file is not valid"),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            let key = new_ed25519_key();
            let encoded = key.to_openssh(LineEnding::LF).context("failed to encode the SSH host key")?;
            write_private(path, encoded.as_bytes()).await?;
            tracing::info!(path = %path.display(), "created a new SSH host key");
            Ok(key)
        }
        Err(error) => Err(error).with_context(|| format!("failed to read {}", path.display())),
    }
}

pub fn host_fingerprint(key: &PrivateKey) -> String {
    key.fingerprint(HashAlg::default()).to_string()
}

#[cfg(unix)]
async fn write_private(path: &Path, contents: &[u8]) -> anyhow::Result<()> {
    use tokio::io::AsyncWriteExt;
    let mut file = tokio::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(path)
        .await
        .with_context(|| format!("failed to create {}", path.display()))?;
    file.write_all(contents).await?;
    file.sync_all().await?;
    Ok(())
}

#[cfg(not(unix))]
async fn write_private(path: &Path, contents: &[u8]) -> anyhow::Result<()> {
    tokio::fs::write(path, contents)
        .await
        .with_context(|| format!("failed to create {}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_garbage_and_multiple_lines() {
        assert!(parse_public_key("not a key").is_err());
        assert!(parse_public_key("ssh-ed25519 AAAA\nssh-ed25519 BBBB").is_err());
    }

    #[test]
    fn generated_keys_round_trip() {
        let key = new_ed25519_key();
        let line = key.public_key().to_openssh().unwrap();
        let parsed = parse_public_key(&format!("{line} me@laptop")).unwrap();
        assert_eq!(parsed.fingerprint, fingerprint(key.public_key()));
        assert!(parsed.fingerprint.starts_with("SHA256:"));
    }
}
