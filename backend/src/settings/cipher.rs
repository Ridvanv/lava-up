//! Encryption of integration secrets at rest (AES-256-GCM).
//!
//! The key is derived from the server's master key (`TWO_FACTOR_ENCRYPTION_KEY`) as
//! SHA-256(label || key), so integration secrets never share a key with TOTP secrets.
//! Stored layout: `version (1 byte) || nonce (12 bytes) || ciphertext + tag`. The setting's name
//! is the associated data, so a ciphertext copied to another column fails to decrypt.

use aes_gcm::{
    Aes256Gcm, KeyInit, Nonce,
    aead::{Aead, Payload},
};
use anyhow::{anyhow, bail};
use sha2::{Digest, Sha256};

use crate::config::EncryptionKey;

const VERSION: u8 = 1;
const NONCE_LEN: usize = 12;
const LABEL: &[u8] = b"lavaup/integration-settings/v1";

#[derive(Clone)]
pub struct SettingsCipher {
    cipher: Aes256Gcm,
}

impl SettingsCipher {
    pub fn new(master: &EncryptionKey) -> Self {
        let derived: [u8; 32] = Sha256::new()
            .chain_update(LABEL)
            .chain_update(master.bytes())
            .finalize()
            .into();
        Self {
            cipher: Aes256Gcm::new(&derived.into()),
        }
    }

    pub fn encrypt(&self, field: &str, plaintext: &[u8]) -> anyhow::Result<Vec<u8>> {
        let mut nonce = [0u8; NONCE_LEN];
        getrandom::fill(&mut nonce)
            .map_err(|error| anyhow!("OS random number generator failed: {error}"))?;
        let ciphertext = self
            .cipher
            .encrypt(
                &Nonce::from(nonce),
                Payload {
                    msg: plaintext,
                    aad: field.as_bytes(),
                },
            )
            .map_err(|_| anyhow!("integration secret encryption failed"))?;
        let mut stored = Vec::with_capacity(1 + NONCE_LEN + ciphertext.len());
        stored.push(VERSION);
        stored.extend_from_slice(&nonce);
        stored.extend_from_slice(&ciphertext);
        Ok(stored)
    }

    pub fn decrypt(&self, field: &str, stored: &[u8]) -> anyhow::Result<Vec<u8>> {
        let Some((&version, rest)) = stored.split_first() else {
            bail!("empty integration ciphertext");
        };
        if version != VERSION {
            bail!("unknown integration ciphertext version {version}");
        }
        let Some((nonce, ciphertext)) = rest.split_first_chunk::<NONCE_LEN>() else {
            bail!("truncated integration ciphertext");
        };
        self.cipher
            .decrypt(
                &Nonce::from(*nonce),
                Payload {
                    msg: ciphertext,
                    aad: field.as_bytes(),
                },
            )
            .map_err(|_| anyhow!("integration secret {field} could not be decrypted"))
    }
}

/// The last four characters of a secret, for "••••a1b2" in the UI.
pub fn hint(secret: &str) -> String {
    let chars: Vec<char> = secret.chars().collect();
    chars[chars.len().saturating_sub(4)..].iter().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cipher() -> SettingsCipher {
        SettingsCipher::new(
            &"MDEyMzQ1Njc4OWFiY2RlZjAxMjM0NTY3ODlhYmNkZWY="
                .parse()
                .unwrap(),
        )
    }

    #[test]
    fn round_trips_and_binds_the_field() {
        let stored = cipher().encrypt("github.token", b"ghp_secret").unwrap();
        assert_eq!(
            cipher().decrypt("github.token", &stored).unwrap(),
            b"ghp_secret"
        );
        assert!(cipher().decrypt("github.webhook_secret", &stored).is_err());
    }

    #[test]
    fn hints_show_the_last_four_characters() {
        assert_eq!(hint("ghp_abcdef1234"), "1234");
        assert_eq!(hint("ab"), "ab");
    }
}
