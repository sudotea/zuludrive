use crate::auth::totp;
use crate::clock::now_unix;
use crate::db::two_factor;
use crate::error::{AppError, AppResult};
use crate::models::user::User;
use crate::services::two_factor::recovery_codes;
use crate::state::AppState;

pub enum UsedFactor {
    AuthenticatorCode,
    RecoveryCode,
}

pub fn decrypt_secret(state: &AppState, user_id: &str, secret_encrypted: &str) -> AppResult<Vec<u8>> {
    Ok(state.secret_key.decrypt(secret_encrypted, user_id)?)
}

pub async fn check_code(state: &AppState, user: &User, code: &str) -> AppResult<UsedFactor> {
    let now = now_unix();

    if totp::looks_like_code(code) {
        let record = two_factor::find_totp(&state.database.writer, &user.id)
            .await?
            .filter(|record| record.confirmed_at.is_some())
            .ok_or(AppError::InvalidSecondFactor)?;
        let secret = decrypt_secret(state, &user.id, &record.secret_encrypted)?;
        let step = totp::matching_step(&secret, code, now, record.last_used_step).ok_or(AppError::InvalidSecondFactor)?;

        if !two_factor::claim_step(&state.database.writer, &user.id, step).await? {
            return Err(AppError::InvalidSecondFactor);
        }
        return Ok(UsedFactor::AuthenticatorCode);
    }

    let code_hash = recovery_codes::hash_code(code);
    if two_factor::use_recovery_code(&state.database.writer, &user.id, &code_hash, now).await? {
        return Ok(UsedFactor::RecoveryCode);
    }
    Err(AppError::InvalidSecondFactor)
}
