//! Redis-backed cache store.

use std::time::Duration;

use redis::{Value, cmd};

use super::CacheStore;
use crate::infra::{
    BoxFuture,
    redis::{Redis, RedisUnavailable},
};

/// Keys deleted per `SCAN` round in `delete_prefix`.
const SCAN_BATCH: usize = 500;

pub struct RedisCacheStore {
    redis: Redis,
}

impl RedisCacheStore {
    pub fn new(redis: Redis) -> Self {
        Self { redis }
    }

    async fn delete_matching(&self, prefix: &str) -> Result<(), RedisUnavailable> {
        let pattern = format!("{}*", escape_glob(prefix));
        let mut cursor: u64 = 0;
        loop {
            let (next_cursor, keys): (u64, Vec<String>) = self
                .redis
                .query(
                    cmd("SCAN")
                        .arg(cursor)
                        .arg("MATCH")
                        .arg(&pattern)
                        .arg("COUNT")
                        .arg(SCAN_BATCH),
                )
                .await?;
            if !keys.is_empty() {
                self.redis.query::<Value>(cmd("UNLINK").arg(&keys)).await?;
            }
            if next_cursor == 0 {
                return Ok(());
            }
            cursor = next_cursor;
        }
    }
}

impl CacheStore for RedisCacheStore {
    fn get<'a>(&'a self, key: &'a str) -> BoxFuture<'a, Result<Option<Vec<u8>>, RedisUnavailable>> {
        Box::pin(async move { self.redis.query(cmd("GET").arg(key)).await })
    }

    fn set<'a>(
        &'a self,
        key: &'a str,
        value: Vec<u8>,
        ttl: Duration,
    ) -> BoxFuture<'a, Result<(), RedisUnavailable>> {
        let milliseconds = u64::try_from(ttl.as_millis()).unwrap_or(u64::MAX).max(1);
        Box::pin(async move {
            self.redis
                .query::<Value>(cmd("SET").arg(key).arg(value).arg("PX").arg(milliseconds))
                .await
                .map(drop)
        })
    }

    fn get_many<'a>(
        &'a self,
        keys: &'a [String],
    ) -> BoxFuture<'a, Result<Vec<Option<Vec<u8>>>, RedisUnavailable>> {
        Box::pin(async move { self.redis.query(cmd("MGET").arg(keys)).await })
    }

    fn set_if_absent<'a>(
        &'a self,
        key: &'a str,
        value: Vec<u8>,
        ttl: Duration,
    ) -> BoxFuture<'a, Result<bool, RedisUnavailable>> {
        let milliseconds = u64::try_from(ttl.as_millis()).unwrap_or(u64::MAX).max(1);
        Box::pin(async move {
            // `SET NX` answers OK when it stored the value and nil when the key existed.
            let stored: Option<String> = self
                .redis
                .query(
                    cmd("SET")
                        .arg(key)
                        .arg(value)
                        .arg("NX")
                        .arg("PX")
                        .arg(milliseconds),
                )
                .await?;
            Ok(stored.is_some())
        })
    }

    fn delete<'a>(&'a self, keys: &'a [String]) -> BoxFuture<'a, Result<(), RedisUnavailable>> {
        Box::pin(async move {
            self.redis
                .query::<Value>(cmd("UNLINK").arg(keys))
                .await
                .map(drop)
        })
    }

    fn delete_prefix<'a>(&'a self, prefix: &'a str) -> BoxFuture<'a, Result<(), RedisUnavailable>> {
        Box::pin(self.delete_matching(prefix))
    }

    fn ping(&self) -> BoxFuture<'_, Result<(), RedisUnavailable>> {
        Box::pin(async move { self.redis.query::<Value>(&cmd("PING")).await.map(drop) })
    }
}

/// Escapes Redis glob characters so a prefix only matches literally.
fn escape_glob(prefix: &str) -> String {
    let mut escaped = String::with_capacity(prefix.len());
    for character in prefix.chars() {
        if matches!(character, '*' | '?' | '[' | ']' | '\\') {
            escaped.push('\\');
        }
        escaped.push(character);
    }
    escaped
}

#[cfg(test)]
mod tests {
    #[test]
    fn glob_characters_are_escaped() {
        assert_eq!(super::escape_glob("a*b?[c]\\"), "a\\*b\\?\\[c\\]\\\\");
        assert_eq!(
            super::escape_glob("lavaup:v1:session:"),
            "lavaup:v1:session:"
        );
    }
}
