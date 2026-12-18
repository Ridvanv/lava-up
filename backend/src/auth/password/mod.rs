//! Password hashing with Argon2id.
//!
//! Parameters: argon2 crate defaults = Argon2id, 19 MiB memory, 2 iterations,
//! 1 lane (the OWASP-recommended baseline). The PHC string stores the parameters,
//! so they can be raised later without breaking existing hashes.
//!
//! Hashing is CPU- and memory-heavy, so it runs on the blocking thread pool and
//! a semaphore caps how many hashes run at once (protects against login floods).

mod policy;

pub use policy::{MAX_CHARS, Password};

use std::sync::LazyLock;

use anyhow::anyhow;
use argon2::{
    Argon2,
    password_hash::{PasswordHasher, PasswordVerifier, phc::PasswordHash},
};
use tokio::sync::Semaphore;

use crate::error::AppResult;

static HASH_PERMITS: LazyLock<Semaphore> = LazyLock::new(|| {
    let cpus = std::thread::available_parallelism().map_or(2, usize::from);
    Semaphore::new(cpus)
});

/// Verified against when the account does not exist, so response time does not
/// reveal whether an email is registered. Computed with the same parameters as
/// real hashes, so both take the same time to verify.
static DUMMY_HASH: LazyLock<anyhow::Result<String>> =
    LazyLock::new(|| hash_blocking("timing-equalizer-not-a-real-password"));

/// Computes the dummy hash up front, so the first login is not slower and a
/// broken hasher stops startup instead of failing logins later.
pub fn warm_up() -> anyhow::Result<()> {
    dummy_hash().map(drop)
}

fn dummy_hash() -> anyhow::Result<&'static str> {
    DUMMY_HASH
        .as_deref()
        .map_err(|error| anyhow!("dummy hash unavailable: {error}"))
}

pub async fn hash(password: &Password) -> AppResult<String> {
    let password = password.expose().to_owned();
    run_blocking(move || hash_blocking(&password)).await
}

/// Checks `password` against `stored`. With no stored hash, a dummy hash is
/// checked instead and the result is always `false`.
pub async fn verify(password: &str, stored: Option<&str>) -> AppResult<bool> {
    let password = password.to_owned();
    let (hash, real) = match stored {
        Some(hash) => (hash.to_owned(), true),
        None => (dummy_hash()?.to_owned(), false),
    };
    let matches = run_blocking(move || verify_blocking(&password, &hash)).await?;
    Ok(real && matches)
}

fn hash_blocking(password: &str) -> anyhow::Result<String> {
    Argon2::default()
        .hash_password(password.as_bytes())
        .map(|hash| hash.to_string())
        .map_err(|error| anyhow!("password hashing failed: {error}"))
}

fn verify_blocking(password: &str, hash: &str) -> anyhow::Result<bool> {
    let parsed =
        PasswordHash::new(hash).map_err(|error| anyhow!("stored hash is invalid: {error}"))?;
    Ok(Argon2::default()
        .verify_password(password.as_bytes(), &parsed)
        .is_ok())
}

async fn run_blocking<T, F>(work: F) -> AppResult<T>
where
    F: FnOnce() -> anyhow::Result<T> + Send + 'static,
    T: Send + 'static,
{
    let _permit = HASH_PERMITS
        .acquire()
        .await
        .map_err(|error| anyhow!("hash semaphore closed: {error}"))?;
    let result = tokio::task::spawn_blocking(work)
        .await
        .map_err(|error| anyhow!("hashing task failed: {error}"))??;
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn hash_and_verify_round_trip() {
        let password = Password::parse("correct horse battery".into()).unwrap();
        let hash = hash(&password).await.unwrap();
        assert!(hash.starts_with("$argon2id$"));
        assert!(verify("correct horse battery", Some(&hash)).await.unwrap());
        assert!(!verify("wrong password!!", Some(&hash)).await.unwrap());
    }

    #[tokio::test]
    async fn missing_hash_never_verifies() {
        assert!(
            !verify("timing-equalizer-not-a-real-password", None)
                .await
                .unwrap()
        );
    }
}
