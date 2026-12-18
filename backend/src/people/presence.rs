//! Who is online, kept in Redis rather than written to Postgres on every heartbeat.
//!
//! A heartbeat sets a short-lived `presence` key (it expires when the app closes), and
//! `last_seen_at` in Postgres is refreshed at most every [`SAVE_EVERY`] for "last seen"
//! after the key is gone. Without Redis every heartbeat is written to Postgres, so
//! presence still works, only with more writes. The people directory (names and
//! statuses), read by every open app each minute, is cached briefly and dropped
//! whenever a status or profile changes.

use std::{collections::HashMap, time::Duration};

use sqlx::PgPool;
use time::OffsetDateTime;
use uuid::Uuid;

use super::repository::{self, PresenceRow};
use crate::infra::cache::Cache;

/// Online for this long after a heartbeat; clients beat every minute.
pub const ONLINE: Duration = Duration::from_secs(120);
/// How often a heartbeat also refreshes `last_seen_at` in Postgres.
const SAVE_EVERY: Duration = Duration::from_secs(5 * 60);
const DIRECTORY_TTL: Duration = Duration::from_secs(30);
const MODULE: &str = "people";

fn online_key(cache: &Cache, user_id: Uuid) -> String {
    cache.key(MODULE, &format!("online:{user_id}"))
}

fn directory_key(cache: &Cache) -> String {
    cache.key(MODULE, "directory")
}

/// Marks the person online; writes Postgres only when it is due (or Redis is down).
pub async fn beat(
    cache: &Cache,
    db: &PgPool,
    user_id: Uuid,
    time_zone: Option<&str>,
) -> Result<(), sqlx::Error> {
    let now = OffsetDateTime::now_utc().unix_timestamp();
    cache.set(&online_key(cache, user_id), &now, ONLINE).await;
    let saved_key = cache.key(MODULE, &format!("saved:{user_id}"));
    if cache.claim(&saved_key, SAVE_EVERY).await != Some(false) {
        repository::heartbeat(db, user_id, time_zone).await?;
    }
    Ok(())
}

/// Last heartbeat per person still within [`ONLINE`]; absent means offline (or Redis down).
pub async fn live(cache: &Cache, user_ids: &[Uuid]) -> HashMap<Uuid, OffsetDateTime> {
    let keys: Vec<String> = user_ids.iter().map(|id| online_key(cache, *id)).collect();
    user_ids
        .iter()
        .zip(cache.get_many::<i64>(&keys).await)
        .filter_map(|(id, seen)| {
            let seen = OffsetDateTime::from_unix_timestamp(seen?).ok()?;
            Some((*id, seen))
        })
        .collect()
}

/// Everyone's name and status, from the cache when it is fresh.
pub async fn directory(cache: &Cache, db: &PgPool) -> Result<Vec<PresenceRow>, sqlx::Error> {
    let rows = cache
        .get_or_load(&directory_key(cache), DIRECTORY_TTL, || async {
            repository::presence(db).await.map(Some)
        })
        .await?;
    Ok(rows.unwrap_or_default())
}

/// Call after a status, name or profile change so the next read sees it.
pub async fn forget_directory(cache: &Cache) {
    cache.delete(&[directory_key(cache)]).await;
}

/// Whether someone is online and when they were last seen, from Redis and Postgres together.
pub fn seen(
    stored: Option<OffsetDateTime>,
    live: Option<OffsetDateTime>,
) -> (bool, Option<OffsetDateTime>) {
    let last_seen = stored.max(live);
    let recent =
        stored.is_some_and(|seen| (OffsetDateTime::now_utc() - seen).unsigned_abs() < ONLINE);
    (live.is_some() || recent, last_seen)
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use time::Duration as Span;

    use super::*;
    use crate::infra::cache::InMemoryCacheStore;

    #[test]
    fn redis_or_a_recent_save_means_online() {
        let now = OffsetDateTime::now_utc();
        let old = now - Span::hours(3);
        assert_eq!(seen(Some(old), Some(now)), (true, Some(now)));
        assert_eq!(seen(Some(old), None), (false, Some(old)));
        assert!(seen(Some(now - Span::seconds(30)), None).0, "Redis down");
        assert_eq!(seen(None, None), (false, None));
    }

    #[tokio::test]
    async fn live_reads_heartbeats_in_order() {
        let cache = Cache::new(Arc::new(InMemoryCacheStore::default()), "test");
        let (here, away) = (Uuid::now_v7(), Uuid::now_v7());
        let now = OffsetDateTime::now_utc().unix_timestamp();
        cache.set(&online_key(&cache, here), &now, ONLINE).await;
        let found = live(&cache, &[away, here]).await;
        assert_eq!(found.len(), 1);
        assert_eq!(
            found.get(&here).map(|seen| seen.unix_timestamp()),
            Some(now)
        );
    }
}
