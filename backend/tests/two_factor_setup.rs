//! Turning 2FA on and off, recovery codes, and the admin reset.

mod common;

use common::{
    PASSWORD, TestApp,
    two_factor::{DISABLE, ENABLE, RECOVERY_CODES, SETUP, code, enable},
};
use lava_up::users::model::Role;
use serde_json::json;
use sqlx::PgPool;

#[sqlx::test]
async fn enabling_returns_recovery_codes_and_signs_out_other_sessions(db: PgPool) {
    let app = TestApp::new(db);
    let (user_id, laptop) = app.logged_in("dev@example.com", Role::Developer).await;
    let phone = app.client();
    phone
        .login("dev@example.com", PASSWORD)
        .await
        .assert_status(200);

    let setup = laptop.post(SETUP, json!({})).await;
    setup.assert_status(200);
    let uri = setup.body["otpauth_uri"].as_str().unwrap();
    assert!(
        uri.starts_with("otpauth://totp/Lava%20Up:dev%40example.com?"),
        "{uri}"
    );

    let (_, codes) = enable(&laptop).await;
    assert_eq!(codes.len(), 10);
    assert_eq!(codes[0].len(), 19, "xxxx-xxxx-xxxx-xxxx");

    let me = laptop.get("/api/v1/auth/me").await;
    me.assert_status(200);
    assert_eq!(me.body["two_factor_enabled"], true);
    phone.get("/api/v1/auth/me").await.assert_status(401);

    assert!(
        app.audit_actions(user_id)
            .await
            .contains(&"two_factor_enabled".to_owned())
    );
    let email = app.mailer.last_to("dev@example.com").unwrap();
    assert!(email.text.contains("was turned on"), "{}", email.text);

    laptop.post(SETUP, json!({})).await.assert_status(409);
}

#[sqlx::test]
async fn enabling_needs_a_started_setup_the_password_and_a_correct_code(db: PgPool) {
    let app = TestApp::new(db);
    let (_, client) = app.logged_in("dev@example.com", Role::Developer).await;

    let no_setup = client
        .post(ENABLE, json!({ "password": PASSWORD, "code": "123456" }))
        .await;
    no_setup.assert_status(409);

    let setup = client.post(SETUP, json!({})).await;
    let secret = setup.body["secret"].as_str().unwrap().to_owned();

    let wrong_password = client
        .post(
            ENABLE,
            json!({ "password": "wrong password!!", "code": code(&secret, 0) }),
        )
        .await;
    wrong_password.assert_status(422);
    assert!(wrong_password.body["error"]["fields"]["password"].is_string());

    let wrong_code = client
        .post(ENABLE, json!({ "password": PASSWORD, "code": "000000" }))
        .await;
    wrong_code.assert_status(422);
    assert!(wrong_code.body["error"]["fields"]["code"].is_string());

    let malformed = client
        .post(ENABLE, json!({ "password": PASSWORD, "code": "12ab" }))
        .await;
    malformed.assert_status(422);

    let me = client.get("/api/v1/auth/me").await;
    assert_eq!(me.body["two_factor_enabled"], false, "still off");
}

#[sqlx::test]
async fn regenerating_replaces_codes_and_disabling_needs_a_factor(db: PgPool) {
    let app = TestApp::new(db);
    let (user_id, client) = app.logged_in("dev@example.com", Role::Developer).await;
    let (secret, old_codes) = enable(&client).await;

    let fresh = client
        .post(
            RECOVERY_CODES,
            json!({ "password": PASSWORD, "code": code(&secret, 1) }),
        )
        .await;
    fresh.assert_status(200);
    let new_codes = fresh.body["recovery_codes"].as_array().unwrap().clone();
    assert_ne!(new_codes[0].as_str().unwrap(), old_codes[0]);

    let old_code = client
        .post(
            DISABLE,
            json!({ "password": PASSWORD, "recovery_code": old_codes[0] }),
        )
        .await;
    old_code.assert_status(422);
    assert!(old_code.body["error"]["fields"]["recovery_code"].is_string());

    let both = client
        .post(
            DISABLE,
            json!({ "password": PASSWORD, "code": "123456", "recovery_code": "x" }),
        )
        .await;
    both.assert_status(422);

    client
        .post(
            DISABLE,
            json!({ "password": PASSWORD, "recovery_code": new_codes[0] }),
        )
        .await
        .assert_status(204);
    let me = client.get("/api/v1/auth/me").await;
    assert_eq!(me.body["two_factor_enabled"], false);
    client
        .post(DISABLE, json!({ "password": PASSWORD, "code": "123456" }))
        .await
        .assert_status(409);

    let actions = app.audit_actions(user_id).await;
    for action in [
        "recovery_codes_regenerated",
        "recovery_code_used",
        "two_factor_disabled",
    ] {
        assert!(
            actions.contains(&action.to_owned()),
            "{action} in {actions:?}"
        );
    }
}

#[sqlx::test]
async fn admins_can_reset_a_users_two_factor(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let (user_id, developer) = app.logged_in("dev@example.com", Role::Developer).await;
    enable(&developer).await;
    let path = format!("/api/v1/users/{user_id}/two-factor");

    developer.delete(&path).await.assert_status(403);
    admin.delete(&path).await.assert_status(204);
    admin.delete(&path).await.assert_status(409);
    admin
        .delete(&format!(
            "/api/v1/users/{}/two-factor",
            uuid::Uuid::now_v7()
        ))
        .await
        .assert_status(404);

    let login = app.client().login("dev@example.com", PASSWORD).await;
    login.assert_status(200);
    assert_eq!(
        login.body["status"], "authenticated",
        "password alone again"
    );

    assert!(
        app.audit_actions(user_id)
            .await
            .contains(&"two_factor_reset".to_owned())
    );
    let email = app.mailer.last_to("dev@example.com").unwrap();
    assert!(email.text.contains("reset by an administrator"));
}
