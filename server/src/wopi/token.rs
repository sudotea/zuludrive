use data_encoding::BASE64URL_NOPAD;

use crate::auth::secret_key::SecretKey;

const SIGNING_PURPOSE: &str = "wopi-access";
pub const TOKEN_LIFETIME_SECONDS: i64 = 10 * 60 * 60;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccessGrant {
    pub file_id: String,
    pub user_id: String,
    pub can_write: bool,
    pub suggest_only: bool,
    pub expires_at: i64,
}

fn mode_letter(grant: &AccessGrant) -> &'static str {
    match (grant.can_write, grant.suggest_only) {
        (true, true) => "s",
        (true, false) => "w",
        (false, _) => "r",
    }
}

pub fn issue(secret_key: &SecretKey, grant: &AccessGrant) -> String {
    let message = format!(
        "{}.{}.{}.{}",
        grant.file_id,
        grant.user_id,
        mode_letter(grant),
        grant.expires_at
    );
    let signature = BASE64URL_NOPAD.encode(&secret_key.sign(SIGNING_PURPOSE, message.as_bytes()));
    format!("{message}.{signature}")
}

pub fn verify(secret_key: &SecretKey, token: &str, file_id: &str, now: i64) -> Option<AccessGrant> {
    let (message, signature) = token.rsplit_once('.')?;
    let signature = BASE64URL_NOPAD.decode(signature.as_bytes()).ok()?;
    if !secret_key.verify_signature(SIGNING_PURPOSE, message.as_bytes(), &signature) {
        return None;
    }
    let parts: Vec<&str> = message.split('.').collect();
    let [token_file_id, user_id, mode, expires_at] = parts.as_slice() else {
        return None;
    };
    let expires_at: i64 = expires_at.parse().ok()?;
    if *token_file_id != file_id || expires_at <= now {
        return None;
    }
    Some(AccessGrant {
        file_id: token_file_id.to_string(),
        user_id: user_id.to_string(),
        can_write: *mode == "w" || *mode == "s",
        suggest_only: *mode == "s",
        expires_at,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grant() -> AccessGrant {
        AccessGrant {
            file_id: "file-1".to_string(),
            user_id: "user-1".to_string(),
            can_write: true,
            suggest_only: false,
            expires_at: 2_000,
        }
    }

    #[test]
    fn tokens_are_bound_to_one_file_and_expire() {
        let key = SecretKey::from_bytes(&[9u8; 32]);
        let token = issue(&key, &grant());
        assert_eq!(verify(&key, &token, "file-1", 1_000), Some(grant()));
        assert_eq!(verify(&key, &token, "file-2", 1_000), None);
        assert_eq!(verify(&key, &token, "file-1", 2_000), None);
        assert_eq!(verify(&key, &token.replace(".w.", ".r."), "file-1", 1_000), None);
    }
}
