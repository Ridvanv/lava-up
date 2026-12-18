//! Encryption of TOTP secrets at rest with AES-256-GCM.
//!
//! Stored layout: `version (1 byte) || nonce (12 bytes) || ciphertext + tag`.
//! The user id is the associated data, so a ciphertext copied to another user's
//! row fails to decrypt. The version byte leaves room for key rotation later.

use aes_gcm::{
    Aes256Gcm, KeyInit, Nonce,
    aead::{Aead, Payload},
};
use anyhow::{anyhow, bail};
use uuid::Uuid;

use super::TotpSecret;
use crate::config::EncryptionKey;

const VERSION: u8 = 1;
const NONCE_LEN: usize = 12;

#[derive(Clone)]
pub struct SecretCipher {
    cipher: Aes256Gcm,
}

impl SecretCipher {
    pub fn new(key: &EncryptionKey) -> Self {
        Self {
            cipher: Aes256Gcm::new(key.bytes().into()),
        }
    }

    pub fn encrypt(&self, secret: &TotpSecret, user_id: Uuid) -> anyhow::Result<Vec<u8>> {
        let mut nonce = [0u8; NONCE_LEN];
        getrandom::fill(&mut nonce)
            .map_err(|error| anyhow!("OS random number generator failed: {error}"))?;
        let payload = Payload {
            msg: secret.as_bytes(),
            aad: user_id.as_bytes(),
        };
        let ciphertext = self
            .cipher
            .encrypt(&Nonce::from(nonce), payload)
            .map_err(|_| anyhow!("TOTP secret encryption failed"))?;

        let mut stored = Vec::with_capacity(1 + NONCE_LEN + ciphertext.len());
        stored.push(VERSION);
        stored.extend_from_slice(&nonce);
        stored.extend_from_slice(&ciphertext);
        Ok(stored)
    }

    pub fn decrypt(&self, stored: &[u8], user_id: Uuid) -> anyhow::Result<TotpSecret> {
        let Some((&version, rest)) = stored.split_first() else {
            bail!("empty TOTP ciphertext");
        };
        if version != VERSION {
            bail!("unknown TOTP ciphertext version {version}");
        }
        let Some((nonce, ciphertext)) = rest.split_first_chunk::<NONCE_LEN>() else {
            bail!("truncated TOTP ciphertext");
        };
        let payload = Payload {
            msg: ciphertext,
            aad: user_id.as_bytes(),
        };
        let plaintext = self
            .cipher
            .decrypt(&Nonce::from(*nonce), payload)
            .map_err(|_| anyhow!("TOTP secret could not be decrypted (wrong key or user)"))?;
        Ok(TotpSecret::from_bytes(plaintext))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cipher(key: &str) -> SecretCipher {
        SecretCipher::new(&key.parse().unwrap())
    }

    const KEY: &str = "AAECAwQFBgcICQoLDA0ODxAREhMUFRYXGBkaGxwdHh8=";
    const OTHER_KEY: &str = "HwAeAB0AHAAbABoAGQAYABcAFgAVABQAEwASABEAEAA=";

    #[test]
    fn round_trips_and_binds_to_the_user_and_key() {
        let secret = TotpSecret::generate().unwrap();
        let user = Uuid::now_v7();
        let stored = cipher(KEY).encrypt(&secret, user).unwrap();

        assert_eq!(stored.len(), 1 + 12 + 20 + 16);
        let decrypted = cipher(KEY).decrypt(&stored, user).unwrap();
        assert_eq!(decrypted.as_bytes(), secret.as_bytes());

        assert!(
            cipher(KEY).decrypt(&stored, Uuid::now_v7()).is_err(),
            "other user"
        );
        assert!(
            cipher(OTHER_KEY).decrypt(&stored, user).is_err(),
            "other key"
        );
        assert!(
            cipher(KEY).decrypt(&stored[..10], user).is_err(),
            "truncated"
        );
    }

    #[test]
    fn nonces_are_fresh() {
        let secret = TotpSecret::generate().unwrap();
        let user = Uuid::now_v7();
        let first = cipher(KEY).encrypt(&secret, user).unwrap();
        let second = cipher(KEY).encrypt(&secret, user).unwrap();
        assert_ne!(first, second);
    }
}
