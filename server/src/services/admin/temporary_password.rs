use rand::Rng;

const ALPHABET: &[u8] = b"abcdefghjkmnpqrstuvwxyzABCDEFGHJKMNPQRSTUVWXYZ23456789";
const GROUP_COUNT: usize = 4;
const GROUP_LENGTH: usize = 4;

pub fn generate() -> String {
    let mut random = rand::rng();
    (0..GROUP_COUNT)
        .map(|_| {
            (0..GROUP_LENGTH)
                .map(|_| ALPHABET[random.random_range(0..ALPHABET.len())] as char)
                .collect::<String>()
        })
        .collect::<Vec<_>>()
        .join("-")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn passwords_are_long_enough_and_differ() {
        let first = generate();
        assert_eq!(first.len(), GROUP_COUNT * GROUP_LENGTH + GROUP_COUNT - 1);
        assert_ne!(first, generate());
    }
}
