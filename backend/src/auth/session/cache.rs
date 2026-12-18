//! Short-lived cache of session lookups, so most requests skip the session query.
//!
//! The cached entry carries the user's role, which is also what permission checks
//! use; permissions are computed from the role in code, so they need no cache of
//! their own.
//!
//! Every change that revokes a session or changes the user behind it deletes the
//! affected entries after the database commit. If that delete fails (Redis
//! outage), the short TTL bounds how long a stale entry can be used.

use std::{future::Future, time::Duration};

use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use time::OffsetDateTime;

use crate::{auth::repository::ActiveSession, infra::cache::Cache};

pub const SESSION_CACHE_TTL: Duration = Duration::from_secs(30);
const MODULE: &str = "session";

#[derive(Clone)]
pub struct SessionCache {
    cache: Cache,
}

impl SessionCache {
    pub fn new(cache: Cache) -> Self {
        Self { cache }
    }

    /// The session for `token_hash`, from the cache or loaded with `load`.
    /// Entries past their own expiry are ignored even if still cached.
    pub async fn find_or_load<F, Fut>(
        &self,
        token_hash: &[u8],
        load: F,
    ) -> Result<Option<ActiveSession>, sqlx::Error>
    where
        F: FnOnce() -> Fut + Send,
        Fut: Future<Output = Result<Option<ActiveSession>, sqlx::Error>> + Send,
    {
        let session = self
            .cache
            .get_or_load(&self.key(token_hash), SESSION_CACHE_TTL, load)
            .await?;
        Ok(session.filter(|session| session.expires_at > OffsetDateTime::now_utc()))
    }

    /// Drops cached lookups for these access-token hashes.
    pub async fn invalidate(&self, token_hashes: &[Vec<u8>]) {
        let keys: Vec<String> = token_hashes.iter().map(|hash| self.key(hash)).collect();
        self.cache.delete(&keys).await;
    }

    fn key(&self, token_hash: &[u8]) -> String {
        self.cache.key(MODULE, &URL_SAFE_NO_PAD.encode(token_hash))
    }
}
