//! Fixed-window rate limiter kept in process memory.
//!
//! Correct for a single backend instance. Used in tests and as the fallback
//! of the Redis limiter while Redis is unavailable.

use std::{
    collections::HashMap,
    sync::{Mutex, PoisonError},
    time::{Duration, Instant},
};

use super::{RateLimit, RateLimiter};
use crate::infra::BoxFuture;

/// Prune expired windows when the map grows beyond this many keys...
const PRUNE_THRESHOLD: usize = 10_000;
/// ...and at most this often, so a flood of new keys cannot make every request scan the map.
const PRUNE_INTERVAL: Duration = Duration::from_secs(1);

struct Window {
    resets_at: Instant,
    count: u32,
}

#[derive(Default)]
struct Windows {
    map: HashMap<String, Window>,
    last_pruned: Option<Instant>,
}

#[derive(Default)]
pub struct InMemoryRateLimiter {
    windows: Mutex<Windows>,
}

impl InMemoryRateLimiter {
    fn hit_now(&self, key: &str, limit: RateLimit, now: Instant) -> Result<(), Duration> {
        let mut state = self.windows.lock().unwrap_or_else(PoisonError::into_inner);
        let prune_due = state
            .last_pruned
            .is_none_or(|last| now.saturating_duration_since(last) >= PRUNE_INTERVAL);
        if state.map.len() > PRUNE_THRESHOLD && prune_due {
            state.map.retain(|_, window| window.resets_at > now);
            state.last_pruned = Some(now);
        }

        let window = state.map.entry(key.to_owned()).or_insert(Window {
            resets_at: now + limit.window,
            count: 0,
        });
        if window.resets_at <= now {
            window.resets_at = now + limit.window;
            window.count = 0;
        }

        window.count = window.count.saturating_add(1);
        if window.count > limit.max_requests {
            Err(window.resets_at - now)
        } else {
            Ok(())
        }
    }
}

impl RateLimiter for InMemoryRateLimiter {
    fn hit<'a>(&'a self, key: &'a str, limit: RateLimit) -> BoxFuture<'a, Result<(), Duration>> {
        let result = self.hit_now(key, limit, Instant::now());
        Box::pin(async move { result })
    }

    fn prune(&self) {
        let now = Instant::now();
        let mut state = self.windows.lock().unwrap_or_else(PoisonError::into_inner);
        state.map.retain(|_, window| window.resets_at > now);
        state.last_pruned = Some(now);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LIMIT: RateLimit = RateLimit {
        max_requests: 2,
        window: Duration::from_secs(60),
    };

    #[test]
    fn blocks_after_limit_and_resets_after_window() {
        let limiter = InMemoryRateLimiter::default();
        let start = Instant::now();

        assert!(limiter.hit_now("k", LIMIT, start).is_ok());
        assert!(limiter.hit_now("k", LIMIT, start).is_ok());
        let retry = limiter.hit_now("k", LIMIT, start + Duration::from_secs(10));
        assert_eq!(retry, Err(Duration::from_secs(50)));

        assert!(
            limiter.hit_now("other", LIMIT, start).is_ok(),
            "keys are independent"
        );
        assert!(
            limiter.hit_now("k", LIMIT, start + LIMIT.window).is_ok(),
            "window reset"
        );
    }

    #[test]
    fn expired_windows_are_pruned_once_the_map_is_large_and_not_on_every_request() {
        let limiter = InMemoryRateLimiter::default();
        let start = Instant::now();
        for index in 0..=PRUNE_THRESHOLD {
            limiter.hit_now(&index.to_string(), LIMIT, start).ok();
        }
        let later = start + LIMIT.window;
        limiter.hit_now("fresh", LIMIT, later).ok();
        let pruned_size = limiter.windows.lock().unwrap().map.len();
        assert_eq!(pruned_size, 1, "only the fresh window survives");

        // Many keys again, all live: no scan happens within the interval.
        for index in 0..=PRUNE_THRESHOLD {
            limiter
                .hit_now(&format!("again-{index}"), LIMIT, later)
                .ok();
        }
        assert!(limiter.windows.lock().unwrap().map.len() > PRUNE_THRESHOLD);
        limiter.hit_now("one-more", LIMIT, later).ok();
        assert!(
            limiter.windows.lock().unwrap().map.len() > PRUNE_THRESHOLD,
            "pruning waits for the interval"
        );
    }
}
