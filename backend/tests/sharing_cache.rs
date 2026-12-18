//! Revocation against real Redis: the cached resolution is dropped after the
//! Postgres commit, and every view rechecks the source of truth.

mod common;

use std::sync::Arc;

use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use common::{TestApp, redis_url, sharing, unique_namespace, workspaces};
use lava_up::{
    infra::{
        cache::{Cache, RedisCacheStore},
        redis::Redis,
        token,
    },
    users::model::Role,
};
use serde_json::Value;
use sqlx::PgPool;

#[expect(
    clippy::unwrap_used,
    reason = "test helper; a bad REDIS_URL fails the test"
)]
fn cache(namespace: &str) -> Cache {
    let redis = Redis::connect(&redis_url()).unwrap();
    Cache::new(Arc::new(RedisCacheStore::new(redis)), namespace)
}

#[sqlx::test]
async fn revoked_link_is_removed_from_redis_and_fails_immediately(db: PgPool) {
    let namespace = unique_namespace();
    let app = TestApp::with_redis(db, &redis_url(), &namespace);
    let cache = cache(&namespace);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let anonymous = app.client();
    let workspace = workspaces::create(&admin, "Engineering").await;

    let link = sharing::create_link(&admin, "workspace", &workspace).await;
    let token = link["token"].as_str().unwrap();
    let key = cache.key("shares", &URL_SAFE_NO_PAD.encode(token::hash(token)));
    sharing::view_public(&anonymous, token, "workspace", &workspace)
        .await
        .assert_status(200);
    assert!(cache.get::<Value>(&key).await.is_some());

    admin
        .delete(&sharing::item(link["id"].as_str().unwrap()))
        .await
        .assert_status(204);
    assert!(cache.get::<Value>(&key).await.is_none());
    sharing::view_public(&anonymous, token, "workspace", &workspace)
        .await
        .assert_status(400);
}

#[sqlx::test]
async fn revoked_grant_is_removed_from_redis_and_fails_immediately(db: PgPool) {
    let namespace = unique_namespace();
    let app = TestApp::with_redis(db, &redis_url(), &namespace);
    let cache = cache(&namespace);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let (grantee_id, grantee) = app.logged_in("grantee@example.com", Role::Developer).await;
    let workspace = workspaces::create(&admin, "Engineering").await;

    let grant = sharing::create_grant(&admin, "workspace", &workspace, "grantee@example.com").await;
    let key = cache.key("shares", &format!("{grantee_id}:workspace:{workspace}"));
    sharing::view_granted(&grantee, "workspace", &workspace)
        .await
        .assert_status(200);
    assert!(cache.get::<Value>(&key).await.is_some());

    admin
        .delete(&sharing::item(grant["id"].as_str().unwrap()))
        .await
        .assert_status(204);
    assert!(cache.get::<Value>(&key).await.is_none());
    sharing::view_granted(&grantee, "workspace", &workspace)
        .await
        .assert_status(404);
}
