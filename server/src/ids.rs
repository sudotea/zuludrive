use rand::RngCore;
use uuid::Uuid;

use crate::hex::to_hex;

const BLOB_ID_BYTES: usize = 16;

pub fn new_id() -> String {
    Uuid::now_v7().to_string()
}

pub fn is_valid_id(value: &str) -> bool {
    Uuid::parse_str(value).is_ok()
}

pub fn new_blob_id() -> String {
    let mut bytes = [0u8; BLOB_ID_BYTES];
    rand::rng().fill_bytes(&mut bytes);
    to_hex(&bytes)
}

pub fn is_valid_blob_id(value: &str) -> bool {
    value.len() == BLOB_ID_BYTES * 2 && value.bytes().all(|byte| byte.is_ascii_hexdigit())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blob_ids_are_valid_hex() {
        let blob_id = new_blob_id();
        assert!(is_valid_blob_id(&blob_id));
        assert!(!is_valid_blob_id("../../etc/passwd"));
    }

    #[test]
    fn ids_are_uuids() {
        assert!(is_valid_id(&new_id()));
        assert!(!is_valid_id("root"));
    }
}
