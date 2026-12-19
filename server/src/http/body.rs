use axum::body::Bytes;
use futures_util::{Stream, StreamExt};

use crate::error::{AppError, AppResult};

pub async fn read_limited<S, E>(body: S, max_bytes: usize, too_large_message: &str) -> AppResult<Vec<u8>>
where
    S: Stream<Item = Result<Bytes, E>>,
    E: std::fmt::Display,
{
    let mut body = std::pin::pin!(body);
    let mut collected = Vec::new();
    while let Some(chunk) = body.next().await {
        let chunk = chunk.map_err(|error| AppError::Validation(format!("Upload was interrupted: {error}")))?;
        if collected.len() + chunk.len() > max_bytes {
            return Err(AppError::Validation(too_large_message.to_string()));
        }
        collected.extend_from_slice(&chunk);
    }
    Ok(collected)
}
