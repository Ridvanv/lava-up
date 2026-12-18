//! In-process cache store for tests and single-instance development.
//! Behaves like Redis for get/set/delete with expiry; can simulate an outage.

use std::{
    collections::HashMap,
    sync::{
        Mutex, PoisonError,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};

use super::CacheStore;
use crate::infra::{BoxFuture, redis::RedisUnavailable};

#[derive(Default)]
pub struct InMemoryCacheStore {
    entries: Mutex<HashMap<String, (Vec<u8>, Instant)>>,
    unavailable: AtomicBool,
}

impl InMemoryCacheStore {
    /// Makes every call fail, like Redis being down.
    pub fn set_unavailable(&self, unavailable: bool) {
        self.unavailable.store(unavailable, Ordering::Relaxed);
    }

    /// Number of live entries (for tests).
    pub fn len(&self) -> usize {
        let now = Instant::now();
        self.lock()
            .values()
            .filter(|(_, expires_at)| *expires_at > now)
            .count()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, HashMap<String, (Vec<u8>, Instant)>> {
        self.entries.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn check(&self) -> Result<(), RedisUnavailable> {
        if self.unavailable.load(Ordering::Relaxed) {
            return Err(RedisUnavailable::simulated());
        }
        Ok(())
    }

    fn get_now(&self, key: &str, now: Instant) -> Result<Option<Vec<u8>>, RedisUnavailable> {
        self.check()?;
        let mut entries = self.lock();
        match entries.get(key) {
            Some((value, expires_at)) if *expires_at > now => Ok(Some(value.clone())),
            Some(_) => {
                entries.remove(key);
                Ok(None)
            }
            None => Ok(None),
        }
    }
}

impl CacheStore for InMemoryCacheStore {
    fn get<'a>(&'a self, key: &'a str) -> BoxFuture<'a, Result<Option<Vec<u8>>, RedisUnavailable>> {
        let result = self.get_now(key, Instant::now());
        Box::pin(async move { result })
    }

    fn set<'a>(
        &'a self,
        key: &'a str,
        value: Vec<u8>,
        ttl: Duration,
    ) -> BoxFuture<'a, Result<(), RedisUnavailable>> {
        let result = self.check().map(|()| {
            self.lock()
                .insert(key.to_owned(), (value, Instant::now() + ttl));
        });
        Box::pin(async move { result })
    }

    fn get_many<'a>(
        &'a self,
        keys: &'a [String],
    ) -> BoxFuture<'a, Result<Vec<Option<Vec<u8>>>, RedisUnavailable>> {
        let now = Instant::now();
        let result = keys.iter().map(|key| self.get_now(key, now)).collect();
        Box::pin(async move { result })
    }

    fn set_if_absent<'a>(
        &'a self,
        key: &'a str,
        value: Vec<u8>,
        ttl: Duration,
    ) -> BoxFuture<'a, Result<bool, RedisUnavailable>> {
        let now = Instant::now();
        let result = self.check().map(|()| {
            let mut entries = self.lock();
            let live = entries
                .get(key)
                .is_some_and(|(_, expires_at)| *expires_at > now);
            if !live {
                entries.insert(key.to_owned(), (value, now + ttl));
            }
            !live
        });
        Box::pin(async move { result })
    }

    fn delete<'a>(&'a self, keys: &'a [String]) -> BoxFuture<'a, Result<(), RedisUnavailable>> {
        let result = self.check().map(|()| {
            let mut entries = self.lock();
            for key in keys {
                entries.remove(key);
            }
        });
        Box::pin(async move { result })
    }

    fn delete_prefix<'a>(&'a self, prefix: &'a str) -> BoxFuture<'a, Result<(), RedisUnavailable>> {
        let result = self.check().map(|()| {
            self.lock().retain(|key, _| !key.starts_with(prefix));
        });
        Box::pin(async move { result })
    }

    fn ping(&self) -> BoxFuture<'_, Result<(), RedisUnavailable>> {
        let result = self.check();
        Box::pin(async move { result })
    }
}
