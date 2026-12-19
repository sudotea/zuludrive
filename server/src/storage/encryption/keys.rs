use std::path::{Path, PathBuf};

use anyhow::{Context, anyhow, bail};
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use chacha20poly1305::aead::{Aead, Payload};
use chacha20poly1305::{Key, KeyInit, XChaCha20Poly1305, XNonce};
use hmac::{Hmac, Mac};
use rand::RngCore;
use sha2::Sha256;

use crate::config::EncryptionConfig;
use crate::hex::to_hex;

pub const MASTER_KEY_BYTES: usize = 32;
pub const KEY_ID_BYTES: usize = 8;
pub const DATA_KEY_BYTES: usize = 32;
pub const WRAP_NONCE_BYTES: usize = 24;
pub const WRAPPED_KEY_BYTES: usize = DATA_KEY_BYTES + 16;

const KEY_ID_LABEL: &[u8] = b"zuludrive blob key id";
const KEY_FORMAT_HINT: &str =
    "an encryption key must be 32 random bytes written as base64 (create one with \"zuludrive generate-encryption-key\")";

pub type KeyId = [u8; KEY_ID_BYTES];
pub type DataKey = [u8; DATA_KEY_BYTES];

pub struct WrappedKey {
    pub nonce: [u8; WRAP_NONCE_BYTES],
    pub sealed: [u8; WRAPPED_KEY_BYTES],
}

pub struct MasterKey {
    id: KeyId,
    cipher: XChaCha20Poly1305,
}

impl MasterKey {
    pub fn from_bytes(bytes: &[u8; MASTER_KEY_BYTES]) -> Self {
        let mut derivation = <Hmac<Sha256> as Mac>::new_from_slice(bytes).expect("HMAC accepts any key length");
        derivation.update(KEY_ID_LABEL);
        let digest = derivation.finalize().into_bytes();
        let mut id = [0u8; KEY_ID_BYTES];
        id.copy_from_slice(&digest[..KEY_ID_BYTES]);
        Self {
            id,
            cipher: XChaCha20Poly1305::new(Key::from_slice(bytes)),
        }
    }

    pub fn parse(text: &str) -> anyhow::Result<Self> {
        let decoded = STANDARD.decode(text.trim()).map_err(|_| anyhow!(KEY_FORMAT_HINT))?;
        let bytes: [u8; MASTER_KEY_BYTES] = decoded.try_into().map_err(|_| anyhow!(KEY_FORMAT_HINT))?;
        Ok(Self::from_bytes(&bytes))
    }

    pub fn id(&self) -> &KeyId {
        &self.id
    }

    pub fn id_text(&self) -> String {
        to_hex(&self.id)
    }

    pub fn wrap(&self, data_key: &DataKey, context: &[u8]) -> anyhow::Result<WrappedKey> {
        let mut nonce = [0u8; WRAP_NONCE_BYTES];
        rand::rng().fill_bytes(&mut nonce);
        let sealed = self
            .cipher
            .encrypt(XNonce::from_slice(&nonce), Payload { msg: data_key, aad: context })
            .map_err(|_| anyhow!("failed to lock a file key"))?;
        let sealed = sealed
            .try_into()
            .map_err(|_| anyhow!("a locked file key has an unexpected length"))?;
        Ok(WrappedKey { nonce, sealed })
    }

    pub fn unwrap(&self, wrapped: &WrappedKey, context: &[u8]) -> anyhow::Result<DataKey> {
        let opened = self
            .cipher
            .decrypt(XNonce::from_slice(&wrapped.nonce), Payload { msg: &wrapped.sealed, aad: context })
            .map_err(|_| anyhow!("the file key could not be unlocked, the stored file may be damaged"))?;
        opened
            .try_into()
            .map_err(|_| anyhow!("an unlocked file key has an unexpected length"))
    }
}

pub fn random_data_key() -> DataKey {
    let mut data_key = [0u8; DATA_KEY_BYTES];
    rand::rng().fill_bytes(&mut data_key);
    data_key
}

pub fn generate_key_text() -> String {
    let mut bytes = [0u8; MASTER_KEY_BYTES];
    rand::rng().fill_bytes(&mut bytes);
    STANDARD.encode(bytes)
}

pub enum KeySource {
    Setting,
    File(PathBuf),
}

#[derive(Default)]
pub struct KeyRing {
    current: Option<MasterKey>,
    previous: Vec<MasterKey>,
    source: Option<KeySource>,
}

fn read_key_file(path: &Path) -> anyhow::Result<MasterKey> {
    let text = std::fs::read_to_string(path)
        .with_context(|| format!("failed to read the encryption key file {}", path.display()))?;
    MasterKey::parse(&text).with_context(|| format!("the encryption key file {} is not valid", path.display()))
}

fn filled(text: &Option<String>) -> Option<&str> {
    text.as_deref().map(str::trim).filter(|text| !text.is_empty())
}

impl KeyRing {
    pub fn load(config: &EncryptionConfig) -> anyhow::Result<Self> {
        let (current, source) = match (filled(&config.key), &config.key_file) {
            (Some(_), Some(_)) => bail!("set either encryption.key or encryption.key_file, not both"),
            (Some(text), None) => (
                Some(MasterKey::parse(text).context("encryption.key is not valid")?),
                Some(KeySource::Setting),
            ),
            (None, Some(path)) => (Some(read_key_file(path)?), Some(KeySource::File(path.clone()))),
            (None, None) => (None, None),
        };

        let mut previous = Vec::new();
        for text in config.previous_keys.iter().filter(|text| !text.trim().is_empty()) {
            previous.push(MasterKey::parse(text).context("one of encryption.previous_keys is not valid")?);
        }
        for path in &config.previous_key_files {
            previous.push(read_key_file(path)?);
        }

        Ok(Self { current, previous, source })
    }

    pub fn current(&self) -> Option<&MasterKey> {
        self.current.as_ref()
    }

    pub fn find(&self, id: &KeyId) -> Option<&MasterKey> {
        self.current
            .iter()
            .chain(self.previous.iter())
            .find(|key| key.id() == id)
    }

    pub fn previous_count(&self) -> usize {
        self.previous.len()
    }

    pub fn source(&self) -> Option<&KeySource> {
        self.source.as_ref()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wrapped_keys_open_only_with_the_same_context() {
        let master = MasterKey::parse(&generate_key_text()).unwrap();
        let data_key = random_data_key();
        let wrapped = master.wrap(&data_key, b"blob-one").unwrap();
        assert_eq!(master.unwrap(&wrapped, b"blob-one").unwrap(), data_key);
        assert!(master.unwrap(&wrapped, b"blob-two").is_err());
    }

    #[test]
    fn keys_must_be_32_bytes_of_base64() {
        assert!(MasterKey::parse("not a key").is_err());
        assert!(MasterKey::parse(&STANDARD.encode([1u8; 16])).is_err());
        assert!(MasterKey::parse(&format!("  {}\n", STANDARD.encode([1u8; 32]))).is_ok());
    }

    #[test]
    fn key_ring_finds_previous_keys() {
        let old_text = generate_key_text();
        let config = EncryptionConfig {
            key: Some(generate_key_text()),
            previous_keys: vec![old_text.clone()],
            ..EncryptionConfig::default()
        };
        let ring = KeyRing::load(&config).unwrap();
        let old_key = MasterKey::parse(&old_text).unwrap();
        assert!(ring.find(old_key.id()).is_some());
        assert!(ring.find(ring.current().unwrap().id()).is_some());
        assert!(ring.find(&[0u8; KEY_ID_BYTES]).is_none());
    }

    #[test]
    fn key_and_key_file_cannot_both_be_set() {
        let config = EncryptionConfig {
            key: Some(generate_key_text()),
            key_file: Some(PathBuf::from("/nowhere")),
            ..EncryptionConfig::default()
        };
        assert!(KeyRing::load(&config).is_err());
    }
}
