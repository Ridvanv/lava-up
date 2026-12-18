//! Shared Redis connection used by the cache and the rate limiter.
//!
//! Redis is an optional speed-up, never the source of truth, so every failure is
//! reported as `RedisUnavailable` and callers degrade (cache miss, local rate
//! limiting). The connection is created lazily: the app starts even if Redis is down.
//!
//! After a failure, Redis is skipped for `BACKOFF` so an outage does not add a
//! connection timeout to every request; the next call after that tries again.

use std::{
    sync::{Arc, Mutex, PoisonError},
    time::{Duration, Instant},
};

use redis::{
    Client, Cmd, FromRedisValue, Pipeline,
    aio::{ConnectionManager, ConnectionManagerConfig},
};

const CONNECT_TIMEOUT: Duration = Duration::from_millis(500);
const RESPONSE_TIMEOUT: Duration = Duration::from_millis(500);
const BACKOFF: Duration = Duration::from_secs(5);

#[derive(Debug, thiserror::Error)]
#[error("redis unavailable: {0}")]
pub struct RedisUnavailable(String);

impl RedisUnavailable {
    /// Used by in-memory stand-ins to simulate an outage in tests.
    pub fn simulated() -> Self {
        Self("simulated outage".into())
    }
}

#[derive(Clone)]
pub struct Redis {
    connection: ConnectionManager,
    /// While set and in the future, calls fail immediately instead of waiting on Redis.
    skip_until: Arc<Mutex<Option<Instant>>>,
}

impl Redis {
    /// Validates the URL and prepares a lazy, self-reconnecting connection.
    /// Does not contact Redis.
    pub fn connect(url: &str) -> Result<Self, redis::RedisError> {
        let client = Client::open(url)?;
        let config = ConnectionManagerConfig::new()
            .set_connection_timeout(Some(CONNECT_TIMEOUT))
            .set_response_timeout(Some(RESPONSE_TIMEOUT))
            .set_number_of_retries(1);
        Ok(Self {
            connection: ConnectionManager::new_lazy_with_config(client, config)?,
            skip_until: Arc::default(),
        })
    }

    pub async fn query<T: FromRedisValue>(&self, command: &Cmd) -> Result<T, RedisUnavailable> {
        self.guard()?;
        let mut connection = self.connection.clone();
        let result = command.query_async(&mut connection).await;
        self.record(result)
    }

    pub async fn query_pipeline<T: FromRedisValue>(
        &self,
        pipeline: &Pipeline,
    ) -> Result<T, RedisUnavailable> {
        self.guard()?;
        let mut connection = self.connection.clone();
        let result = pipeline.query_async(&mut connection).await;
        self.record(result)
    }

    fn guard(&self) -> Result<(), RedisUnavailable> {
        let skip_until = *self
            .skip_until
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        match skip_until {
            Some(until) if Instant::now() < until => {
                Err(RedisUnavailable("skipped after a recent failure".into()))
            }
            _ => Ok(()),
        }
    }

    fn record<T>(&self, result: redis::RedisResult<T>) -> Result<T, RedisUnavailable> {
        let mut skip_until = self
            .skip_until
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        match result {
            Ok(value) => {
                if skip_until.take().is_some() {
                    tracing::info!("redis reachable again");
                }
                Ok(value)
            }
            Err(error) => {
                if skip_until.is_none() {
                    tracing::warn!(error = %error, "redis unavailable; degrading");
                }
                *skip_until = Some(Instant::now() + BACKOFF);
                Err(RedisUnavailable(error.to_string()))
            }
        }
    }
}
