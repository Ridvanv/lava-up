//! Secure random tokens (sessions, CSRF, activation and reset links).
//!
//! The client receives the token; only its SHA-256 hash is stored. Tokens are
//! 256 bits of OS randomness, so a fast hash is sufficient (no need for Argon2).

use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use sha2::{Digest, Sha256};

/// Upper bound for tokens accepted from clients; real tokens are 43 characters.
pub const MAX_TOKEN_LEN: usize = 128;

pub struct GeneratedToken {
    /// Sent to the client. Never stored or logged.
    pub token: String,
    /// Stored in the database.
    pub hash: Vec<u8>,
}

pub fn generate() -> anyhow::Result<GeneratedToken> {
    let mut bytes = [0u8; 32];
    getrandom::fill(&mut bytes)
        .map_err(|error| anyhow::anyhow!("OS random number generator failed: {error}"))?;
    let token = URL_SAFE_NO_PAD.encode(bytes);
    let hash = hash(&token);
    Ok(GeneratedToken { token, hash })
}

pub fn hash(token: &str) -> Vec<u8> {
    Sha256::digest(token.as_bytes()).to_vec()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tokens_are_unique_and_hash_matches() {
        let first = generate().unwrap();
        let second = generate().unwrap();
        assert_ne!(first.token, second.token);
        assert_eq!(first.token.len(), 43);
        assert_eq!(hash(&first.token), first.hash);
        assert_eq!(first.hash.len(), 32);
    }
}
