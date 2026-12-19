use std::path::Path;

use anyhow::{Context, anyhow, bail};
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use chacha20poly1305::aead::{Aead, Payload};
use chacha20poly1305::{Key, KeyInit, XChaCha20Poly1305, XNonce};
use hmac::{Hmac, Mac};
use rand::RngCore;
use sha2::Sha256;

const KEY_BYTES: usize = 32;
const NONCE_BYTES: usize = 24;
const SIGNING_KEY_LABEL: &[u8] = b"zuludrive signing key";

type HmacSha256 = Hmac<Sha256>;

pub struct SecretKey {
    cipher: XChaCha20Poly1305,
    signing_key: Vec<u8>,
}

impl SecretKey {
    pub fn from_bytes(bytes: &[u8; KEY_BYTES]) -> Self {
        let mut derivation = <HmacSha256 as Mac>::new_from_slice(bytes).expect("HMAC accepts any key length");
        derivation.update(SIGNING_KEY_LABEL);
        Self {
            cipher: XChaCha20Poly1305::new(Key::from_slice(bytes)),
            signing_key: derivation.finalize().into_bytes().to_vec(),
        }
    }

    fn signer(&self, purpose: &str, message: &[u8]) -> HmacSha256 {
        let mut signer = <HmacSha256 as Mac>::new_from_slice(&self.signing_key).expect("HMAC accepts any key length");
        signer.update(purpose.as_bytes());
        signer.update(&[0]);
        signer.update(message);
        signer
    }

    pub fn sign(&self, purpose: &str, message: &[u8]) -> Vec<u8> {
        self.signer(purpose, message).finalize().into_bytes().to_vec()
    }

    pub fn verify_signature(&self, purpose: &str, message: &[u8], signature: &[u8]) -> bool {
        self.signer(purpose, message).verify_slice(signature).is_ok()
    }

    pub async fn load_or_create(path: &Path) -> anyhow::Result<Self> {
        match tokio::fs::read(path).await {
            Ok(bytes) => {
                let key: [u8; KEY_BYTES] = bytes
                    .try_into()
                    .map_err(|_| anyhow!("{} must hold exactly {KEY_BYTES} bytes", path.display()))?;
                Ok(Self::from_bytes(&key))
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                let mut key = [0u8; KEY_BYTES];
                rand::rng().fill_bytes(&mut key);
                write_private_file(path, &key).await?;
                tracing::info!(path = %path.display(), "created a new server secret key");
                Ok(Self::from_bytes(&key))
            }
            Err(error) => Err(error).with_context(|| format!("failed to read {}", path.display())),
        }
    }

    pub fn encrypt(&self, plaintext: &[u8], context: &str) -> anyhow::Result<String> {
        let mut nonce_bytes = [0u8; NONCE_BYTES];
        rand::rng().fill_bytes(&mut nonce_bytes);
        let sealed = self
            .cipher
            .encrypt(
                XNonce::from_slice(&nonce_bytes),
                Payload { msg: plaintext, aad: context.as_bytes() },
            )
            .map_err(|_| anyhow!("encryption failed"))?;

        let mut combined = nonce_bytes.to_vec();
        combined.extend_from_slice(&sealed);
        Ok(STANDARD.encode(combined))
    }

    pub fn decrypt(&self, encoded: &str, context: &str) -> anyhow::Result<Vec<u8>> {
        let combined = STANDARD.decode(encoded).context("encrypted value is not valid base64")?;
        if combined.len() <= NONCE_BYTES {
            bail!("encrypted value is too short");
        }
        let (nonce_bytes, sealed) = combined.split_at(NONCE_BYTES);
        self.cipher
            .decrypt(XNonce::from_slice(nonce_bytes), Payload { msg: sealed, aad: context.as_bytes() })
            .map_err(|_| anyhow!("decryption failed, the server secret key may have changed"))
    }
}

#[cfg(unix)]
async fn write_private_file(path: &Path, contents: &[u8]) -> anyhow::Result<()> {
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
async fn write_private_file(path: &Path, contents: &[u8]) -> anyhow::Result<()> {
    tokio::fs::write(path, contents)
        .await
        .with_context(|| format!("failed to create {}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn signatures_depend_on_purpose_and_message() {
        let key = SecretKey::from_bytes(&[7u8; KEY_BYTES]);
        let signature = key.sign("preview", b"file.version");

        assert!(key.verify_signature("preview", b"file.version", &signature));
        assert!(!key.verify_signature("other", b"file.version", &signature));
        assert!(!key.verify_signature("preview", b"file.other", &signature));
    }

    #[test]
    fn encrypted_values_round_trip_with_the_same_context() {
        let key = SecretKey::from_bytes(&[7u8; KEY_BYTES]);
        let sealed = key.encrypt(b"totp secret", "user-1").unwrap();

        assert_eq!(key.decrypt(&sealed, "user-1").unwrap(), b"totp secret");
        assert!(key.decrypt(&sealed, "user-2").is_err());
    }

    #[test]
    fn a_different_key_cannot_decrypt() {
        let sealed = SecretKey::from_bytes(&[1u8; KEY_BYTES]).encrypt(b"secret", "user").unwrap();
        assert!(SecretKey::from_bytes(&[2u8; KEY_BYTES]).decrypt(&sealed, "user").is_err());
    }
}
