//! Rate limiting (port + adapters).
//!
//! Production uses Redis so limits are shared across backend instances; the
//! in-process limiter is used by tests and as the Redis fallback.

mod memory;
mod redis;

pub use memory::InMemoryRateLimiter;
pub use redis::RedisRateLimiter;

use std::time::Duration;

use super::BoxFuture;
use crate::error::{AppError, AppResult};

#[derive(Debug, Clone, Copy)]
pub struct RateLimit {
    pub max_requests: u32,
    pub window: Duration,
}

impl RateLimit {
    pub const fn per_minutes(max_requests: u32, minutes: u64) -> Self {
        Self {
            max_requests,
            window: Duration::from_secs(minutes * 60),
        }
    }
}

/// Named limits, so every policy lives in one place.
pub mod policy {
    use super::RateLimit;

    pub const LOGIN_PER_IP: RateLimit = RateLimit::per_minutes(10, 1);
    pub const REFRESH_PER_IP: RateLimit = RateLimit::per_minutes(30, 1);
    pub const FORGOT_PASSWORD_PER_IP: RateLimit = RateLimit::per_minutes(5, 15);
    pub const FORGOT_PASSWORD_PER_EMAIL: RateLimit = RateLimit::per_minutes(3, 60);
    pub const TOKEN_REDEEM_PER_IP: RateLimit = RateLimit::per_minutes(10, 15);
    pub const PASSWORD_CHANGE_PER_USER: RateLimit = RateLimit::per_minutes(5, 15);
    /// Second login step (code or recovery code), on top of the per-challenge attempt limit.
    pub const TWO_FACTOR_LOGIN_PER_IP: RateLimit = RateLimit::per_minutes(10, 1);
    /// Enabling, disabling and regenerating recovery codes (each checks password + code).
    pub const TWO_FACTOR_MANAGE_PER_USER: RateLimit = RateLimit::per_minutes(5, 15);
    /// Anonymous public-link and authenticated grant views.
    pub const SHARE_VIEW_PER_CLIENT: RateLimit = RateLimit::per_minutes(60, 1);
}

pub trait RateLimiter: Send + Sync + 'static {
    /// Records one request for `key`. Returns `Err(retry_after)` when the limit is exceeded.
    fn hit<'a>(&'a self, key: &'a str, limit: RateLimit) -> BoxFuture<'a, Result<(), Duration>>;

    /// Drops expired state. Adapters with native expiry (Redis) can ignore this.
    fn prune(&self) {}
}

/// Records a hit for `scope:key` and turns a rejection into `429 Too Many Requests`.
/// Only the scope is logged: keys can contain IPs or email addresses.
pub async fn enforce(
    limiter: &dyn RateLimiter,
    scope: &'static str,
    key: &str,
    limit: RateLimit,
) -> AppResult<()> {
    let full_key = format!("{scope}:{key}");
    limiter.hit(&full_key, limit).await.map_err(|retry_after| {
        tracing::warn!(scope, "rate limit exceeded");
        AppError::TooManyRequests { retry_after }
    })
}
