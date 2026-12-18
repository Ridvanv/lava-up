//! Refresh-token rotation: staying logged in, reuse detection and limits.

mod common;

use common::{Client, TestApp};
use lava_up::users::model::Role;
use serde_json::json;
use sqlx::PgPool;

const REFRESH: &str = "/api/v1/auth/refresh";

/// Simulates an old copy of the cookies (e.g. stolen) by replaying a refresh
/// token and CSRF token captured earlier.
async fn refresh_with(client: &Client, refresh_token: &str, csrf_token: &str) -> u16 {
    client.set_cookie("lavaup_refresh", refresh_token);
    client.set_cookie("lavaup_csrf", csrf_token);
    client.post(REFRESH, json!({})).await.status
}

#[sqlx::test]
async fn refresh_keeps_the_user_logged_in_after_the_access_session_expires(db: PgPool) {
    let app = TestApp::new(db);
    let (user_id, client) = app.logged_in("dev@example.com", Role::Developer).await;
    let old_session = client.cookie("lavaup_session").unwrap();

    app.expire_access_sessions(user_id).await;
    client.get("/api/v1/auth/me").await.assert_status(401);

    let response = client.post(REFRESH, json!({})).await;
    response.assert_status(200);
    assert_eq!(response.body["user"]["email"], "dev@example.com");
    assert_ne!(
        client.cookie("lavaup_session").unwrap(),
        old_session,
        "token rotated"
    );
    let refresh_cookie = response
        .set_cookies()
        .into_iter()
        .find(|cookie| cookie.starts_with("lavaup_refresh="))
        .unwrap();
    assert!(
        refresh_cookie.contains("Path=/;") || refresh_cookie.ends_with("Path=/"),
        "{refresh_cookie}"
    );
    assert!(refresh_cookie.contains("SameSite=Lax"), "{refresh_cookie}");

    client.get("/api/v1/auth/me").await.assert_status(200);
}

#[sqlx::test]
async fn reusing_an_old_refresh_token_revokes_the_whole_login(db: PgPool) {
    let app = TestApp::new(db);
    let (user_id, client) = app.logged_in("dev@example.com", Role::Developer).await;
    let stolen_refresh = client.cookie("lavaup_refresh").unwrap();
    let stolen_csrf = client.cookie("lavaup_csrf").unwrap();

    client.post(REFRESH, json!({})).await.assert_status(200);
    // Move the rotation outside the grace period, as if the thief came back later.
    sqlx::query!(
        "UPDATE auth.sessions SET revoked_at = now() - interval '5 minutes'
         WHERE user_id = $1 AND replaced_by IS NOT NULL",
        user_id
    )
    .execute(&app.db)
    .await
    .unwrap();

    let attacker = app.client();
    assert_eq!(
        refresh_with(&attacker, &stolen_refresh, &stolen_csrf).await,
        401
    );

    // The legitimate user's current session was revoked too.
    assert_eq!(app.active_sessions(user_id).await, 0);
    client.get("/api/v1/auth/me").await.assert_status(401);
}

#[sqlx::test]
async fn parallel_refresh_with_the_same_token_gets_a_conflict(db: PgPool) {
    let app = TestApp::new(db);
    let (user_id, first_tab) = app.logged_in("dev@example.com", Role::Developer).await;
    let refresh_token = first_tab.cookie("lavaup_refresh").unwrap();
    let csrf_token = first_tab.cookie("lavaup_csrf").unwrap();

    first_tab.post(REFRESH, json!({})).await.assert_status(200);
    let second_tab = app.client();
    assert_eq!(
        refresh_with(&second_tab, &refresh_token, &csrf_token).await,
        409
    );

    // A harmless race does not log the user out.
    assert_eq!(app.active_sessions(user_id).await, 1);
    first_tab.get("/api/v1/auth/me").await.assert_status(200);
}

#[sqlx::test]
async fn refresh_requires_csrf_and_a_refresh_cookie(db: PgPool) {
    let app = TestApp::new(db);
    let (_, client) = app.logged_in("dev@example.com", Role::Developer).await;
    client
        .post_without_csrf(REFRESH, json!({}))
        .await
        .assert_status(403);
    app.client()
        .post(REFRESH, json!({}))
        .await
        .assert_status(401);
}

#[sqlx::test]
async fn logout_also_invalidates_the_refresh_token(db: PgPool) {
    let app = TestApp::new(db);
    let (_, client) = app.logged_in("dev@example.com", Role::Developer).await;
    let refresh_token = client.cookie("lavaup_refresh").unwrap();
    let csrf_token = client.cookie("lavaup_csrf").unwrap();

    client
        .post("/api/v1/auth/logout", json!({}))
        .await
        .assert_status(204);
    assert_eq!(
        refresh_with(&app.client(), &refresh_token, &csrf_token).await,
        401
    );
}

#[sqlx::test]
async fn refresh_stops_working_after_the_maximum_lifetime(db: PgPool) {
    let app = TestApp::new(db);
    let (user_id, client) = app.logged_in("dev@example.com", Role::Developer).await;
    sqlx::query!(
        "UPDATE auth.sessions SET created_at = now() - interval '31 days',
                             expires_at = now() - interval '30 days',
                             refresh_expires_at = now() - interval '1 second',
                             family_expires_at = now() - interval '1 second'
         WHERE user_id = $1",
        user_id
    )
    .execute(&app.db)
    .await
    .unwrap();

    client.post(REFRESH, json!({})).await.assert_status(401);
}
