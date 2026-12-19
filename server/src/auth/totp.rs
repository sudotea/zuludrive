use data_encoding::BASE32_NOPAD;
use hmac::{Hmac, Mac};
use qrcode::QrCode;
use qrcode::render::svg;
use rand::RngCore;
use sha1::Sha1;

use crate::auth::tokens::tokens_match;
use crate::http::percent_encode;

const SECRET_BYTES: usize = 20;
const STEP_SECONDS: i64 = 30;
const CODE_DIGITS: u32 = 6;
const ALLOWED_STEP_DRIFT: i64 = 1;
const QR_SIZE_PIXELS: u32 = 192;

pub fn generate_secret() -> Vec<u8> {
    let mut secret = vec![0u8; SECRET_BYTES];
    rand::rng().fill_bytes(&mut secret);
    secret
}

pub fn encode_secret(secret: &[u8]) -> String {
    BASE32_NOPAD.encode(secret)
}

fn code_for_step(secret: &[u8], step: i64) -> String {
    let mut mac = Hmac::<Sha1>::new_from_slice(secret).expect("HMAC accepts keys of any length");
    mac.update(&(step as u64).to_be_bytes());
    let digest = mac.finalize().into_bytes();

    let offset = (digest[digest.len() - 1] & 0x0f) as usize;
    let truncated = u32::from_be_bytes([
        digest[offset] & 0x7f,
        digest[offset + 1],
        digest[offset + 2],
        digest[offset + 3],
    ]);
    let code = truncated % 10u32.pow(CODE_DIGITS);
    format!("{code:0width$}", width = CODE_DIGITS as usize)
}

pub fn looks_like_code(input: &str) -> bool {
    let digits: String = input.chars().filter(|character| !character.is_whitespace()).collect();
    digits.len() == CODE_DIGITS as usize && digits.chars().all(|character| character.is_ascii_digit())
}

pub fn matching_step(secret: &[u8], input: &str, now_unix: i64, last_used_step: i64) -> Option<i64> {
    let code: String = input.chars().filter(|character| !character.is_whitespace()).collect();
    let current_step = now_unix / STEP_SECONDS;

    (current_step - ALLOWED_STEP_DRIFT..=current_step + ALLOWED_STEP_DRIFT)
        .filter(|step| *step > last_used_step)
        .find(|step| tokens_match(&code, &code_for_step(secret, *step)))
}

pub fn provisioning_url(secret: &[u8], issuer: &str, account: &str) -> String {
    let issuer = percent_encode(issuer);
    format!(
        "otpauth://totp/{issuer}:{account}?secret={secret}&issuer={issuer}&algorithm=SHA1&digits={CODE_DIGITS}&period={STEP_SECONDS}",
        account = percent_encode(account),
        secret = encode_secret(secret),
    )
}

pub fn qr_code_svg(content: &str) -> anyhow::Result<String> {
    let code = QrCode::new(content.as_bytes())?;
    Ok(code
        .render::<svg::Color>()
        .min_dimensions(QR_SIZE_PIXELS, QR_SIZE_PIXELS)
        .quiet_zone(true)
        .dark_color(svg::Color("#000000"))
        .light_color(svg::Color("#ffffff"))
        .build())
}

#[cfg(test)]
mod tests {
    use super::*;

    const RFC_SECRET: &[u8] = b"12345678901234567890";

    #[test]
    fn matches_rfc_6238_reference_values() {
        assert_eq!(code_for_step(RFC_SECRET, 59 / STEP_SECONDS), "287082");
        assert_eq!(code_for_step(RFC_SECRET, 1_111_111_109 / STEP_SECONDS), "081804");
        assert_eq!(code_for_step(RFC_SECRET, 1_234_567_890 / STEP_SECONDS), "005924");
    }

    #[test]
    fn accepts_neighbouring_steps_but_not_reused_ones() {
        let now = 1_234_567_890;
        let previous_code = code_for_step(RFC_SECRET, now / STEP_SECONDS - 1);

        assert!(matching_step(RFC_SECRET, &previous_code, now, 0).is_some());
        assert!(matching_step(RFC_SECRET, &previous_code, now, now / STEP_SECONDS).is_none());
    }

    #[test]
    fn recognises_code_shaped_input() {
        assert!(looks_like_code("123 456"));
        assert!(!looks_like_code("abcde-fghjk"));
    }

    #[test]
    fn provisioning_url_is_encoded() {
        let url = provisioning_url(RFC_SECRET, "Zulu Drive", "a@b.c");
        assert!(url.starts_with("otpauth://totp/Zulu%20Drive:a%40b.c?secret="));
    }
}
