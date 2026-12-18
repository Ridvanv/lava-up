//! Against a real Redis (`docker compose up -d redis`, or `REDIS_URL`): the cache
//! store, rate limits shared between app instances, and running with Redis down.

mod common;

use std::{sync::Arc, time::Duration};

use common::{PASSWORD, TestApp, redis_url, unique_namespace};
use lava_up::{
    infra::{
        cache::{Cache, RedisCacheStore},
        redis::Redis,
    },
    users::model::Role,
};
use sqlx::PgPool;

/// Nothing listens on port 1, so connections are refused immediately.
const UNREACHABLE_REDIS: &str = "redis://127.0.0.1:1";
/// `LOGIN_PER_IP` allows 10 attempts per minute.
const LOGIN_LIMIT: usize = 10;

#[expect(
    clippy::unwrap_used,
    reason = "test helper; a bad REDIS_URL fails the test"
)]
fn redis_cache(namespace: &str) -> Cache {
    let redis = Redis::connect(&redis_url()).unwrap();
    Cache::new(Arc::new(RedisCacheStore::new(redis)), namespace)
}

#[tokio::test]
async fn cache_hit_miss_expiry_and_invalidation() {
    let cache = redis_cache(&unique_namespace());
    assert!(
        cache.is_available().await,
        "start Redis: docker compose up -d redis"
    );
    let key = cache.key("thing", "1");

    assert_eq!(cache.get::<String>(&key).await, None);
    cache
        .set(&key, &"value".to_owned(), Duration::from_secs(60))
        .await;
    assert_eq!(cache.get::<String>(&key).await.as_deref(), Some("value"));
    cache.delete(std::slice::from_ref(&key)).await;
    assert_eq!(cache.get::<String>(&key).await, None);

    cache.set(&key, &1_u32, Duration::from_millis(50)).await;
    tokio::time::sleep(Duration::from_millis(120)).await;
    assert_eq!(cache.get::<u32>(&key).await, None, "expired");

    for id in ["a", "b", "c"] {
        cache
            .set(&cache.key("bulk", id), &1_u32, Duration::from_secs(60))
            .await;
    }
    cache
        .set(&cache.key("keep", "a"), &2_u32, Duration::from_secs(60))
        .await;
    cache.delete_prefix(&cache.module_prefix("bulk")).await;
    assert_eq!(cache.get::<u32>(&cache.key("bulk", "b")).await, None);
    assert_eq!(cache.get::<u32>(&cache.key("keep", "a")).await, Some(2));
}

#[sqlx::test]
async fn rate_limits_are_shared_across_app_instances(db: PgPool) {
    let namespace = unique_namespace();
    let first = TestApp::with_redis(db.clone(), &redis_url(), &namespace);
    let second = TestApp::with_redis(db, &redis_url(), &namespace);
    first.create_user("dev@example.com", Role::Developer).await;

    for _ in 0..LOGIN_LIMIT / 2 {
        first
            .client()
            .login("dev@example.com", "wrong")
            .await
            .assert_status(401);
        second
            .client()
            .login("dev@example.com", "wrong")
            .await
            .assert_status(401);
    }
    let blocked = second.client().login("dev@example.com", PASSWORD).await;
    blocked.assert_status(429);
    assert!(blocked.headers.contains_key("retry-after"));
}

#[sqlx::test]
async fn sessions_are_cached_in_redis_and_invalidated_on_logout(db: PgPool) {
    let app = TestApp::with_redis(db, &redis_url(), &unique_namespace());
    let (_, client) = app.logged_in("dev@example.com", Role::Developer).await;
    client.get("/api/v1/auth/me").await.assert_status(200);
    client.get("/api/v1/auth/me").await.assert_status(200);
    client
        .post("/api/v1/auth/logout", serde_json::json!({}))
        .await
        .assert_status(204);
    client.get("/api/v1/auth/me").await.assert_status(401);

    let ready = app.client().get("/").await;
    assert_eq!(ready.body["redis"], "ok");
}

#[sqlx::test]
async fn with_redis_down_the_app_works_and_still_rate_limits(db: PgPool) {
    let app = TestApp::with_redis(db, UNREACHABLE_REDIS, &unique_namespace());
    let (_, client) = app.logged_in("dev@example.com", Role::Developer).await;
    client.get("/api/v1/auth/me").await.assert_status(200);

    let ready = app.client().get("/").await;
    ready.assert_status(200);
    assert_eq!(ready.body["redis"], "unavailable");

    // One login already happened; the in-process fallback keeps counting.
    let attacker = app.client();
    for _ in 1..LOGIN_LIMIT {
        attacker
            .login("dev@example.com", "wrong")
            .await
            .assert_status(401);
    }
    attacker
        .login("dev@example.com", "wrong")
        .await
        .assert_status(429);
}
