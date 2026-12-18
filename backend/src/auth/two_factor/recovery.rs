//! Recovery codes: single-use backup codes for when the authenticator is lost.
//!
//! Each code is 16 characters of Crockford base32 (80 bits), shown as
//! `xxxx-xxxx-xxxx-xxxx`. With that much entropy a fast hash (SHA-256) is enough
//! to store them, like the other tokens. Input is normalized before hashing:
//! case, spaces and dashes don't matter, and look-alikes are read as Crockford
//! defines them (`o` as `0`, `i` and `l` as `1`).

use anyhow::anyhow;

use crate::infra::token;

pub const RECOVERY_CODE_COUNT: usize = 10;
const CODE_CHARS: usize = 16;
const GROUP_CHARS: usize = 4;
/// Crockford base32: digits and lowercase letters except i, l, o and u.
const ALPHABET: &[u8; 32] = b"0123456789abcdefghjkmnpqrstvwxyz";

/// A freshly generated code: shown to the user once, then only its hash is kept.
pub struct RecoveryCode {
    pub code: String,
    pub hash: Vec<u8>,
}

pub fn generate_recovery_codes() -> anyhow::Result<Vec<RecoveryCode>> {
    (0..RECOVERY_CODE_COUNT).map(|_| generate_one()).collect()
}

fn generate_one() -> anyhow::Result<RecoveryCode> {
    let mut bytes = [0u8; CODE_CHARS];
    getrandom::fill(&mut bytes)
        .map_err(|error| anyhow!("OS random number generator failed: {error}"))?;
    let characters: String = bytes
        .iter()
        .map(|byte| char::from(ALPHABET[usize::from(byte % 32)]))
        .collect();
    let code = characters
        .as_bytes()
        .chunks(GROUP_CHARS)
        .map(|group| String::from_utf8_lossy(group).into_owned())
        .collect::<Vec<_>>()
        .join("-");
    Ok(RecoveryCode {
        hash: hash_normalized(&characters),
        code,
    })
}

/// Hash of a code as typed by the user. `None` if it cannot be a recovery code.
pub fn hash_recovery_code(input: &str) -> Option<Vec<u8>> {
    let normalized: String = input
        .chars()
        .filter(|character| !matches!(character, '-' | ' '))
        .map(|character| match character.to_ascii_lowercase() {
            'o' => '0',
            'i' | 'l' => '1',
            other => other,
        })
        .collect();
    let valid =
        normalized.len() == CODE_CHARS && normalized.bytes().all(|byte| ALPHABET.contains(&byte));
    valid.then(|| hash_normalized(&normalized))
}

fn hash_normalized(normalized: &str) -> Vec<u8> {
    token::hash(normalized)
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn codes_are_unique_formatted_and_hash_like_user_input() {
        let codes = generate_recovery_codes().unwrap();
        assert_eq!(codes.len(), RECOVERY_CODE_COUNT);
        let unique: HashSet<_> = codes.iter().map(|code| code.code.clone()).collect();
        assert_eq!(unique.len(), RECOVERY_CODE_COUNT);

        let first = &codes[0];
        assert_eq!(first.code.len(), 19);
        assert_eq!(first.code.matches('-').count(), 3);
        assert_eq!(hash_recovery_code(&first.code), Some(first.hash.clone()));
        let typed = first.code.to_uppercase().replace('-', " ");
        assert_eq!(hash_recovery_code(&typed), Some(first.hash.clone()));
    }

    #[test]
    fn impossible_codes_are_rejected_without_hashing() {
        assert_eq!(hash_recovery_code(""), None);
        assert_eq!(hash_recovery_code("abcd-efgh"), None);
        assert_eq!(
            hash_recovery_code("uuuu-uuuu-uuuu-uuuu"),
            None,
            "u is not in the alphabet"
        );
        assert_eq!(
            hash_recovery_code("oooo-iiii-llll-0000"),
            hash_recovery_code("0000-1111-1111-0000"),
            "look-alikes are read as digits"
        );
    }
}
