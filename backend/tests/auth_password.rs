//! Password change and password reset.

mod common;

use common::{PASSWORD, TestApp};
use lava_up::users::model::Role;
use serde_json::json;
use sqlx::PgPool;

const NEW_PASSWORD: &str = "a brand new long passphrase";

#[sqlx::test]
async fn reset_flow_changes_password_and_revokes_sessions(db: PgPool) {
    let app = TestApp::new(db);
    let (user_id, old_device) = app.logged_in("dev@example.com", Role::Developer).await;
    let client = app.client();

    client
        .post(
            "/api/v1/auth/password/forgot",
            json!({ "email": "dev@example.com" }),
        )
        .await
        .assert_status(202);
    let token = app.emailed_token("dev@example.com");

    client
        .post(
            "/api/v1/auth/password/reset",
            json!({ "token": token, "password": NEW_PASSWORD }),
        )
        .await
        .assert_status(204);

    assert_eq!(app.active_sessions(user_id).await, 0);
    old_device.get("/api/v1/auth/me").await.assert_status(401);
    client
        .login("dev@example.com", PASSWORD)
        .await
        .assert_status(401);
    client
        .login("dev@example.com", NEW_PASSWORD)
        .await
        .assert_status(200);

    // The link works only once.
    let reused = client
        .post(
            "/api/v1/auth/password/reset",
            json!({ "token": token, "password": NEW_PASSWORD }),
        )
        .await;
    reused.assert_status(400);
    assert_eq!(reused.error_code(), "invalid_token");
}

#[sqlx::test]
async fn forgot_password_does_not_reveal_unknown_emails(db: PgPool) {
    let app = TestApp::new(db);
    app.client()
        .post(
            "/api/v1/auth/password/forgot",
            json!({ "email": "ghost@example.com" }),
        )
        .await
        .assert_status(202);
    assert!(app.mailer.sent().is_empty());
}

#[sqlx::test]
async fn expired_reset_tokens_are_rejected(db: PgPool) {
    let app = TestApp::new(db);
    app.create_user("dev@example.com", Role::Developer).await;
    let client = app.client();
    client
        .post(
            "/api/v1/auth/password/forgot",
            json!({ "email": "dev@example.com" }),
        )
        .await;
    let token = app.emailed_token("dev@example.com");
    sqlx::query!("UPDATE auth.user_tokens SET created_at = now() - interval '2 hours', expires_at = now() - interval '1 hour'")
        .execute(&app.db)
        .await
        .unwrap();

    client
        .post(
            "/api/v1/auth/password/reset",
            json!({ "token": token, "password": NEW_PASSWORD }),
        )
        .await
        .assert_status(400);
}

#[sqlx::test]
async fn weak_new_password_is_rejected_without_burning_the_token(db: PgPool) {
    let app = TestApp::new(db);
    app.create_user("dev@example.com", Role::Developer).await;
    let client = app.client();
    client
        .post(
            "/api/v1/auth/password/forgot",
            json!({ "email": "dev@example.com" }),
        )
        .await;
    let token = app.emailed_token("dev@example.com");

    let weak = client
        .post(
            "/api/v1/auth/password/reset",
            json!({ "token": token, "password": "short" }),
        )
        .await;
    weak.assert_status(422);
    assert!(weak.body["error"]["fields"]["password"].is_string());

    client
        .post(
            "/api/v1/auth/password/reset",
            json!({ "token": token, "password": NEW_PASSWORD }),
        )
        .await
        .assert_status(204);
}

#[sqlx::test]
async fn change_password_keeps_current_session_only(db: PgPool) {
    let app = TestApp::new(db);
    let (user_id, client) = app.logged_in("dev@example.com", Role::Developer).await;
    let other = app.client();
    other
        .login("dev@example.com", PASSWORD)
        .await
        .assert_status(200);

    let wrong = client
        .post(
            "/api/v1/auth/password/change",
            json!({ "current_password": "not my password", "new_password": NEW_PASSWORD }),
        )
        .await;
    wrong.assert_status(422);

    client
        .post(
            "/api/v1/auth/password/change",
            json!({ "current_password": PASSWORD, "new_password": NEW_PASSWORD }),
        )
        .await
        .assert_status(204);

    assert_eq!(app.active_sessions(user_id).await, 1);
    client.get("/api/v1/auth/me").await.assert_status(200);
    other.get("/api/v1/auth/me").await.assert_status(401);
    assert!(
        app.mailer
            .last_to("dev@example.com")
            .unwrap()
            .subject
            .contains("changed")
    );
}
