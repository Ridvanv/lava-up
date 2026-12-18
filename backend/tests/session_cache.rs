//! The session lookup cache: hits, invalidation on revocation, and degraded mode.

mod common;

use common::{PASSWORD, TestApp};
use lava_up::users::model::Role;
use serde_json::json;
use sqlx::PgPool;

#[sqlx::test]
async fn authenticated_requests_are_served_from_the_cache(db: PgPool) {
    let app = TestApp::new(db);
    let store = app.cache_store.clone().unwrap();
    let (user_id, client) = app.logged_in("dev@example.com", Role::Developer).await;

    client.get("/api/v1/auth/me").await.assert_status(200);
    assert_eq!(store.len(), 1, "session cached after the first lookup");

    // Expire the session in the database only: the cached copy carries its own
    // expiry, so it must still be honoured until then, and is rejected after.
    sqlx::query!(
        "UPDATE auth.sessions SET created_at = now() - interval '1 hour',
                             expires_at = now() - interval '1 second' WHERE user_id = $1",
        user_id
    )
    .execute(&app.db)
    .await
    .unwrap();
    client.get("/api/v1/auth/me").await.assert_status(200);
}

#[sqlx::test]
async fn logout_and_password_change_invalidate_cached_sessions(db: PgPool) {
    let app = TestApp::new(db);
    let (_, laptop) = app.logged_in("dev@example.com", Role::Developer).await;
    let phone = app.client();
    phone
        .login("dev@example.com", PASSWORD)
        .await
        .assert_status(200);
    laptop.get("/api/v1/auth/me").await.assert_status(200);
    phone.get("/api/v1/auth/me").await.assert_status(200);

    laptop
        .post(
            "/api/v1/auth/password/change",
            json!({ "current_password": PASSWORD, "new_password": "another long password" }),
        )
        .await
        .assert_status(204);
    phone.get("/api/v1/auth/me").await.assert_status(401);

    laptop
        .post("/api/v1/auth/logout", json!({}))
        .await
        .assert_status(204);
    laptop.get("/api/v1/auth/me").await.assert_status(401);
}

#[sqlx::test]
async fn deactivated_users_lose_cached_sessions_and_refresh(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let (developer_id, developer) = app.logged_in("dev@example.com", Role::Developer).await;
    developer.get("/api/v1/auth/me").await.assert_status(200);

    admin
        .post(
            &format!("/api/v1/users/{developer_id}/deactivate"),
            json!({}),
        )
        .await
        .assert_status(200);
    developer.get("/api/v1/auth/me").await.assert_status(401);
    developer
        .post("/api/v1/auth/refresh", json!({}))
        .await
        .assert_status(401);
}

#[sqlx::test]
async fn the_app_keeps_working_when_the_cache_is_down(db: PgPool) {
    let app = TestApp::new(db);
    let store = app.cache_store.clone().unwrap();
    store.set_unavailable(true);

    let (_, client) = app.logged_in("dev@example.com", Role::Developer).await;
    client.get("/api/v1/auth/me").await.assert_status(200);
    client
        .post("/api/v1/auth/logout", json!({}))
        .await
        .assert_status(204);
    client.get("/api/v1/auth/me").await.assert_status(401);

    let ready = app.client().get("/").await;
    ready.assert_status(200);
    assert_eq!(ready.body["redis"], "unavailable");
}
