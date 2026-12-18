//! Fixed-window rate limiter in Redis, shared by every backend instance.
//!
//! One atomic round trip per hit: `INCR` the window counter, start its expiry on
//! the first hit (`PEXPIRE ... NX`) and read the remaining time.
//! Keys are hashed, so client IPs and email addresses are not stored in Redis.
//!
//! If Redis is unavailable, limits fall back to the in-process limiter: protection
//! stays on (per instance) instead of failing open or blocking every login.

use std::{sync::Arc, time::Duration};

use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use redis::Pipeline;

use super::{InMemoryRateLimiter, RateLimit, RateLimiter};
use crate::infra::{
    BoxFuture,
    redis::{Redis, RedisUnavailable},
    token,
};

pub struct RedisRateLimiter {
    redis: Redis,
    namespace: Arc<str>,
    fallback: InMemoryRateLimiter,
}

impl RedisRateLimiter {
    pub fn new(redis: Redis, namespace: &str) -> Self {
        Self {
            redis,
            namespace: namespace.into(),
            fallback: InMemoryRateLimiter::default(),
        }
    }

    fn redis_key(&self, key: &str) -> String {
        let hashed = URL_SAFE_NO_PAD.encode(token::hash(key));
        format!("{}:v1:rate:{hashed}", self.namespace)
    }

    /// The outer `Result` is Redis availability; the inner one is the limit decision.
    async fn hit_redis(
        &self,
        key: &str,
        limit: RateLimit,
    ) -> Result<Result<(), Duration>, RedisUnavailable> {
        let redis_key = self.redis_key(key);
        let window_ms = u64::try_from(limit.window.as_millis()).unwrap_or(u64::MAX);
        let mut pipeline = Pipeline::new();
        pipeline
            .atomic()
            .cmd("INCR")
            .arg(&redis_key)
            .cmd("PEXPIRE")
            .arg(&redis_key)
            .arg(window_ms)
            .arg("NX")
            .ignore()
            .cmd("PTTL")
            .arg(&redis_key);

        let (count, remaining_ms): (u64, i64) = self.redis.query_pipeline(&pipeline).await?;
        if count <= u64::from(limit.max_requests) {
            return Ok(Ok(()));
        }
        let remaining = u64::try_from(remaining_ms).unwrap_or(window_ms);
        Ok(Err(Duration::from_millis(remaining)))
    }
}

impl RateLimiter for RedisRateLimiter {
    fn hit<'a>(&'a self, key: &'a str, limit: RateLimit) -> BoxFuture<'a, Result<(), Duration>> {
        Box::pin(async move {
            match self.hit_redis(key, limit).await {
                Ok(decision) => decision,
                // Already logged by `Redis`; keep limiting locally.
                Err(_unavailable) => self.fallback.hit(key, limit).await,
            }
        })
    }

    /// Redis expires its own keys; only the fallback windows need pruning.
    fn prune(&self) {
        self.fallback.prune();
    }
}
