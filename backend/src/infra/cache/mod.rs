//! Shared cache (port + adapters) with a small typed API.
//!
//! Postgres is the source of truth. The cache only makes reads cheaper, so it
//! degrades silently: a store error is a miss on read and a no-op on write.
//! Every entry has a TTL, and keys are namespaced and versioned
//! (`<namespace>:v2:<module>:<id>`), built only through [`Cache::key`].
//! Writers update Postgres first and then delete the affected keys.

mod memory;
mod redis;

pub use memory::InMemoryCacheStore;
pub use redis::RedisCacheStore;

use std::{future::Future, sync::Arc, time::Duration};

use serde::{Serialize, de::DeserializeOwned};

use super::{BoxFuture, redis::RedisUnavailable};

/// Bump when the format of cached values changes, so old entries are ignored.
/// v2: cached sessions carry their client kind.
const KEY_VERSION: &str = "v2";

/// Raw byte storage with expiry. Implemented by Redis and by an in-memory store for tests.
pub trait CacheStore: Send + Sync + 'static {
    fn get<'a>(&'a self, key: &'a str) -> BoxFuture<'a, Result<Option<Vec<u8>>, RedisUnavailable>>;
    fn set<'a>(
        &'a self,
        key: &'a str,
        value: Vec<u8>,
        ttl: Duration,
    ) -> BoxFuture<'a, Result<(), RedisUnavailable>>;
    /// Values of many keys in one round trip, in the order asked (`MGET`).
    fn get_many<'a>(
        &'a self,
        keys: &'a [String],
    ) -> BoxFuture<'a, Result<Vec<Option<Vec<u8>>>, RedisUnavailable>>;
    /// Stores the value only if the key is absent (`SET NX`); `true` when it was stored.
    fn set_if_absent<'a>(
        &'a self,
        key: &'a str,
        value: Vec<u8>,
        ttl: Duration,
    ) -> BoxFuture<'a, Result<bool, RedisUnavailable>>;
    fn delete<'a>(&'a self, keys: &'a [String]) -> BoxFuture<'a, Result<(), RedisUnavailable>>;
    fn delete_prefix<'a>(&'a self, prefix: &'a str) -> BoxFuture<'a, Result<(), RedisUnavailable>>;
    fn ping(&self) -> BoxFuture<'_, Result<(), RedisUnavailable>>;
}

#[derive(Clone)]
pub struct Cache {
    store: Arc<dyn CacheStore>,
    namespace: Arc<str>,
}

impl Cache {
    /// `namespace` separates applications (and test runs) sharing one Redis.
    pub fn new(store: Arc<dyn CacheStore>, namespace: &str) -> Self {
        Self {
            store,
            namespace: namespace.into(),
        }
    }

    /// The only way to build a key: `<namespace>:v2:<module>:<id>`.
    pub fn key(&self, module: &str, id: &str) -> String {
        format!("{}:{KEY_VERSION}:{module}:{id}", self.namespace)
    }

    /// Prefix of every key of a module, for [`Cache::delete_prefix`].
    pub fn module_prefix(&self, module: &str) -> String {
        format!("{}:{KEY_VERSION}:{module}:", self.namespace)
    }

    pub async fn get<T: DeserializeOwned + Send>(&self, key: &str) -> Option<T> {
        let bytes = self.store.get(key).await.ok()??;
        match serde_json::from_slice(&bytes) {
            Ok(value) => Some(value),
            Err(error) => {
                tracing::warn!(error = %error, "unreadable cache entry; treating as a miss");
                None
            }
        }
    }

    pub async fn set<T: Serialize + Sync>(&self, key: &str, value: &T, ttl: Duration) {
        match serde_json::to_vec(value) {
            Ok(bytes) => {
                // Failures are logged by the store; the value simply is not cached.
                let _not_cached = self.store.set(key, bytes, ttl).await;
            }
            Err(error) => tracing::error!(error = %error, "cache value could not be serialized"),
        }
    }

    /// Raw bytes (images and other binary values), unlike [`Cache::get`]'s JSON.
    pub async fn get_bytes(&self, key: &str) -> Option<Vec<u8>> {
        self.store.get(key).await.ok()?
    }

    pub async fn set_bytes(&self, key: &str, value: Vec<u8>, ttl: Duration) {
        let _not_cached = self.store.set(key, value, ttl).await;
    }

    /// Many JSON values at once. An unreachable store or an unreadable entry reads as a miss.
    pub async fn get_many<T: DeserializeOwned + Send>(&self, keys: &[String]) -> Vec<Option<T>> {
        if keys.is_empty() {
            return Vec::new();
        }
        match self.store.get_many(keys).await {
            Ok(values) => values
                .into_iter()
                .map(|bytes| bytes.and_then(|bytes| serde_json::from_slice(&bytes).ok()))
                .collect(),
            Err(_) => keys.iter().map(|_| None).collect(),
        }
    }

    /// Claims `key` for `ttl` (a lock or a "done recently" marker).
    /// `Some(true)`: claimed now; `Some(false)`: already held; `None`: the store is unreachable,
    /// so callers decide whether to go ahead without it.
    pub async fn claim(&self, key: &str, ttl: Duration) -> Option<bool> {
        self.store.set_if_absent(key, b"1".to_vec(), ttl).await.ok()
    }

    /// Returns the cached value, or runs `load` and caches what it finds.
    /// `Ok(None)` (not found) is never cached, so missing data is always re-checked.
    pub async fn get_or_load<T, E, F, Fut>(
        &self,
        key: &str,
        ttl: Duration,
        load: F,
    ) -> Result<Option<T>, E>
    where
        T: Serialize + DeserializeOwned + Send + Sync,
        E: Send,
        F: FnOnce() -> Fut + Send,
        Fut: Future<Output = Result<Option<T>, E>> + Send,
    {
        if let Some(cached) = self.get(key).await {
            return Ok(Some(cached));
        }
        let loaded = load().await?;
        if let Some(value) = &loaded {
            self.set(key, value, ttl).await;
        }
        Ok(loaded)
    }

    pub async fn delete(&self, keys: &[String]) {
        if !keys.is_empty() {
            let _not_deleted = self.store.delete(keys).await;
        }
    }

    pub async fn delete_prefix(&self, prefix: &str) {
        let _not_deleted = self.store.delete_prefix(prefix).await;
    }

    pub async fn is_available(&self) -> bool {
        self.store.ping().await.is_ok()
    }
}

#[cfg(test)]
mod tests;
