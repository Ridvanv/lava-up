//! Native-client authentication: bearer tokens, refresh rotation, and keeping
//! browser and native credentials apart.

mod common;

use common::{
    PASSWORD, TestApp,
    two_factor::{TOKEN, TOKEN_REFRESH, TOKEN_TWO_FACTOR, code, enable},
};
use lava_up::users::model::Role;
use serde_json::json;
use sqlx::PgPool;

#[expect(
    clippy::unwrap_used,
    reason = "test helper; a missing field fails the test"
)]
fn text(value: &serde_json::Value) -> String {
    value.as_str().unwrap().to_owned()
}

#[sqlx::test]
async fn bearer_tokens_work_without_cookies_or_csrf(db: PgPool) {
    let app = TestApp::new(db);
    app.create_user("admin@example.com", Role::Admin).await;
    let native = app.native();

    let tokens = native.login("admin@example.com").await;
    assert_eq!(tokens["token_type"], "Bearer");
    assert!(tokens["access_expires_at"].is_string() && tokens["refresh_expires_at"].is_string());
    assert_eq!(tokens["user"]["email"], "admin@example.com");
    let access = text(&tokens["access_token"]);

    let me = native.get("/api/v1/auth/me", &access).await;
    me.assert_status(200);
    assert!(me.body["permissions"].as_array().unwrap().len() > 1);

    // State-changing request without any CSRF header.
    native
        .post(
            "/api/v1/workspaces",
            json!({ "name": "Native" }),
            Some(&access),
        )
        .await
        .assert_status(201);

    native
        .post("/api/v1/auth/logout", json!({}), Some(&access))
        .await
        .assert_status(204);
    native
        .get("/api/v1/auth/me", &access)
        .await
        .assert_status(401);
}

#[sqlx::test]
async fn refresh_rotates_tokens_and_reuse_revokes_the_login(db: PgPool) {
    let app = TestApp::new(db);
    let user_id = app.create_user("dev@example.com", Role::Developer).await;
    let native = app.native();
    let first = native.login("dev@example.com").await;
    let old_refresh = text(&first["refresh_token"]);

    let refreshed = native
        .post(TOKEN_REFRESH, json!({ "refresh_token": old_refresh }), None)
        .await;
    refreshed.assert_status(200);
    let new_access = text(&refreshed.body["access_token"]);
    native
        .get("/api/v1/auth/me", &new_access)
        .await
        .assert_status(200);
    native
        .get("/api/v1/auth/me", &text(&first["access_token"]))
        .await
        .assert_status(401);

    let race = native
        .post(TOKEN_REFRESH, json!({ "refresh_token": old_refresh }), None)
        .await;
    race.assert_status(409);

    sqlx::query!(
        "UPDATE auth.sessions SET revoked_at = now() - interval '1 minute'
         WHERE user_id = $1 AND replaced_by IS NOT NULL",
        user_id
    )
    .execute(&app.db)
    .await
    .unwrap();
    native
        .post(TOKEN_REFRESH, json!({ "refresh_token": old_refresh }), None)
        .await
        .assert_status(401);
    native
        .get("/api/v1/auth/me", &new_access)
        .await
        .assert_status(401);
    assert!(
        app.audit_actions(user_id)
            .await
            .contains(&"refresh_token_reused".to_owned())
    );
}

#[sqlx::test]
async fn browser_and_native_credentials_do_not_mix(db: PgPool) {
    let app = TestApp::new(db);
    let (_, browser) = app.logged_in("dev@example.com", Role::Developer).await;
    let native = app.native();
    let tokens = native.login("dev@example.com").await;
    let access = text(&tokens["access_token"]);
    let web_session = browser.cookie("lavaup_session").unwrap();
    let web_refresh = browser.cookie("lavaup_refresh").unwrap();

    // A browser session cookie sent as a bearer token (would skip CSRF): refused.
    native
        .get("/api/v1/auth/me", &web_session)
        .await
        .assert_status(401);
    // A browser refresh token at the native refresh endpoint: refused.
    native
        .post(TOKEN_REFRESH, json!({ "refresh_token": web_refresh }), None)
        .await
        .assert_status(401);

    // A native token sent as the session cookie: refused.
    let thief = app.client();
    thief.set_cookie("lavaup_session", &access);
    thief.get("/api/v1/auth/me").await.assert_status(401);

    // Cookie and bearer token together: rejected outright.
    let both = browser.get_with_bearer("/api/v1/auth/me", &access).await;
    both.assert_status(400);

    for authorization in ["Basic abc", "Bearer ", "Bearer not-a-real-token", "Token x"] {
        native
            .get_with_authorization("/api/v1/auth/me", authorization)
            .await
            .assert_status(401);
    }
}

#[sqlx::test]
async fn native_login_with_two_factor(db: PgPool) {
    let app = TestApp::new(db);
    let (_, browser) = app.logged_in("dev@example.com", Role::Developer).await;
    let (secret, _) = enable(&browser).await;
    let native = app.native();

    let login = native
        .post(
            TOKEN,
            json!({ "email": "dev@example.com", "password": PASSWORD }),
            None,
        )
        .await;
    login.assert_status(200);
    assert_eq!(login.body["status"], "two_factor_required");
    assert!(login.body.get("access_token").is_none());
    let challenge = text(&login.body["challenge_token"]);

    let done = native
        .post(
            TOKEN_TWO_FACTOR,
            json!({ "challenge_token": challenge, "code": code(&secret, 1) }),
            None,
        )
        .await;
    done.assert_status(200);
    native
        .get("/api/v1/auth/me", &text(&done.body["access_token"]))
        .await
        .assert_status(200);
}
