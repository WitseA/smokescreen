use rand::Rng;

const ALPHABET: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";
pub const CODE_LEN: usize = 6;

pub fn generate() -> String {
    let mut rng = rand::thread_rng();
    (0..CODE_LEN)
        .map(|_| ALPHABET[rng.gen_range(0..ALPHABET.len())] as char)
        .collect()
}

pub fn is_valid(code: &str) -> bool {
    code.len() == CODE_LEN && code.bytes().all(|b| ALPHABET.contains(&b))
}

pub fn normalize(input: &str) -> String {
    input
        .chars()
        .filter(|c| !c.is_whitespace())
        .map(|c| c.to_ascii_uppercase())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generated_codes_are_valid() {
        for _ in 0..100 {
            let c = generate();
            assert!(is_valid(&c), "generated invalid code: {c}");
        }
    }

    #[test]
    fn rejects_ambiguous_chars() {
        assert!(!is_valid("0ABCDE"));
        assert!(!is_valid("OABCDE"));
        assert!(!is_valid("1ABCDE"));
        assert!(!is_valid("IABCDE"));
    }

    #[test]
    fn normalize_uppercases_and_strips_whitespace() {
        assert_eq!(normalize(" ab cde "), "ABCDE");
    }
}
