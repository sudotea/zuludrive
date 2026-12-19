use rand::Rng;

use crate::auth::tokens::hash_token;
use crate::db::two_factor::NewRecoveryCode;
use crate::ids::new_id;

const CODE_COUNT: usize = 10;
const CODE_HALF_LENGTH: usize = 5;
const CODE_ALPHABET: &[u8] = b"abcdefghjkmnpqrstuvwxyz23456789";

pub struct GeneratedCodes {
    pub plain: Vec<String>,
    pub stored: Vec<NewRecoveryCode>,
}

fn random_part() -> String {
    let mut random = rand::rng();
    (0..CODE_HALF_LENGTH)
        .map(|_| CODE_ALPHABET[random.random_range(0..CODE_ALPHABET.len())] as char)
        .collect()
}

pub fn normalize(input: &str) -> String {
    input
        .chars()
        .filter(|character| character.is_ascii_alphanumeric())
        .map(|character| character.to_ascii_lowercase())
        .collect()
}

pub fn hash_code(input: &str) -> String {
    hash_token(&normalize(input))
}

pub fn generate() -> GeneratedCodes {
    let plain: Vec<String> = (0..CODE_COUNT)
        .map(|_| format!("{}-{}", random_part(), random_part()))
        .collect();
    let stored = plain
        .iter()
        .map(|code| NewRecoveryCode {
            id: new_id(),
            code_hash: hash_code(code),
        })
        .collect();
    GeneratedCodes { plain, stored }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codes_are_unique_and_formatted() {
        let codes = generate();
        assert_eq!(codes.plain.len(), CODE_COUNT);
        assert!(codes.plain.iter().all(|code| code.len() == CODE_HALF_LENGTH * 2 + 1));

        let mut unique = codes.plain.clone();
        unique.sort();
        unique.dedup();
        assert_eq!(unique.len(), CODE_COUNT);
    }

    #[test]
    fn hashing_ignores_case_spaces_and_dashes() {
        assert_eq!(hash_code("abcde-fghjk"), hash_code(" ABCDE FGHJK "));
    }
}
