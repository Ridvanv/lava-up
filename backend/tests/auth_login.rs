//! Login, sessions, logout, CSRF, lockout and rate limiting.

mod common;

use common::{PASSWORD, TestApp};
use lava_up::{auth::model::ClientKind, users::model::Role};
use serde_json::json;
use sqlx::PgPool;

#[sqlx::test]
async fn login_sets_secure_cookies_and_me_works(db: PgPool) {
    let app = TestApp::new(db);
    app.create_user("dev@example.com", Role::Developer).await;
    let client = app.client();

    let response = client.login("  DEV@example.com ", PASSWORD).await;
    response.assert_status(200);
    assert_eq!(response.body["user"]["email"], "dev@example.com");
    assert!(response.body["user"].get("password_hash").is_none());
    assert_eq!(
        response.body["csrf_token"].as_str(),
        client.cookie("lavaup_csrf").as_deref()
    );

    let cookies = response.set_cookies().join("\n");
    assert!(cookies.contains("lavaup_session="), "{cookies}");
    assert!(cookies.contains("HttpOnly"), "{cookies}");
    assert!(cookies.contains("SameSite=Lax"), "{cookies}");

    let me = client.get("/api/v1/auth/me").await;
    me.assert_status(200);
    assert_eq!(me.body["role"], "developer");
}

#[sqlx::test]
async fn wrong_password_and_unknown_email_look_identical(db: PgPool) {
    let app = TestApp::new(db);
    app.create_user("dev@example.com", Role::Developer).await;
    let client = app.client();

    let wrong = client.login("dev@example.com", "wrong password here").await;
    let unknown = client.login("nobody@example.com", PASSWORD).await;
    wrong.assert_status(401);
    unknown.assert_status(401);
    assert_eq!(wrong.body, unknown.body);
    assert_eq!(wrong.error_code(), "invalid_credentials");
}

#[sqlx::test]
async fn protected_routes_require_a_session(db: PgPool) {
    let client = TestApp::new(db).client();
    let response = client.get("/api/v1/auth/me").await;
    response.assert_status(401);
    assert_eq!(response.error_code(), "unauthenticated");
}

#[sqlx::test]
async fn logout_revokes_the_session(db: PgPool) {
    let app = TestApp::new(db);
    let (user_id, client) = app.logged_in("dev@example.com", Role::Developer).await;
    let stolen_cookie = client.cookie("lavaup_session").unwrap();

    client
        .post("/api/v1/auth/logout", json!({}))
        .await
        .assert_status(204);
    assert!(client.cookie("lavaup_session").is_none(), "cookie cleared");
    assert_eq!(app.active_sessions(user_id).await, 0);

    // Reusing the old token fails: the server-side session is gone.
    let session = app
        .state
        .auth
        .authenticate(&stolen_cookie, ClientKind::Web)
        .await
        .unwrap();
    assert!(session.is_none(), "revoked session token still works");
}

#[sqlx::test]
async fn logout_all_ends_sessions_on_every_device(db: PgPool) {
    let app = TestApp::new(db);
    let (user_id, laptop) = app.logged_in("dev@example.com", Role::Developer).await;
    let phone = app.client();
    phone
        .login("dev@example.com", PASSWORD)
        .await
        .assert_status(200);
    assert_eq!(app.active_sessions(user_id).await, 2);

    laptop
        .post("/api/v1/auth/logout-all", json!({}))
        .await
        .assert_status(204);
    phone.get("/api/v1/auth/me").await.assert_status(401);
}

#[sqlx::test]
async fn state_changing_requests_require_csrf_token(db: PgPool) {
    let app = TestApp::new(db);
    let (_, client) = app.logged_in("dev@example.com", Role::Developer).await;
    let response = client
        .post_without_csrf("/api/v1/auth/logout", json!({}))
        .await;
    response.assert_status(403);
    assert_eq!(response.error_code(), "csrf_failed");
}

#[sqlx::test]
async fn expired_access_sessions_are_rejected(db: PgPool) {
    let app = TestApp::new(db);
    let (user_id, client) = app.logged_in("dev@example.com", Role::Developer).await;
    app.expire_access_sessions(user_id).await;
    client.get("/api/v1/auth/me").await.assert_status(401);
}

#[sqlx::test]
async fn account_locks_after_five_failures(db: PgPool) {
    let app = TestApp::new(db);
    app.create_user("dev@example.com", Role::Developer).await;
    let client = app.client();
    for _ in 0..5 {
        client
            .login("dev@example.com", "wrong password here")
            .await
            .assert_status(401);
    }
    // Locked: even the correct password is refused, with the same generic error.
    client
        .login("dev@example.com", PASSWORD)
        .await
        .assert_status(401);
}

#[sqlx::test]
async fn login_is_rate_limited_per_client(db: PgPool) {
    let app = TestApp::new(db);
    let client = app.client();
    for _ in 0..10 {
        client
            .login("x@example.com", "wrong password here")
            .await
            .assert_status(401);
    }
    let response = client.login("x@example.com", "wrong password here").await;
    response.assert_status(429);
    assert!(response.headers.contains_key("retry-after"));
}
