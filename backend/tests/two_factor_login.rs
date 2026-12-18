//! The two-step browser login: password first, then a code or a recovery code.

mod common;

use common::{
    PASSWORD, TestApp,
    two_factor::{LOGIN_TWO_FACTOR, TOKEN_TWO_FACTOR, challenge, code, enable, second_step},
};
use lava_up::users::model::Role;
use serde_json::json;
use sqlx::PgPool;

#[sqlx::test]
async fn the_password_alone_no_longer_logs_in(db: PgPool) {
    let app = TestApp::new(db);
    let (user_id, setup_client) = app.logged_in("dev@example.com", Role::Developer).await;
    let (secret, _) = enable(&setup_client).await;

    let browser = app.client();
    let token = challenge(&browser).await;
    assert!(browser.cookie("lavaup_session").is_none(), "no session yet");
    browser.get("/api/v1/auth/me").await.assert_status(401);

    let wrong = browser
        .post(
            LOGIN_TWO_FACTOR,
            second_step(&token, json!({ "code": "000000" })),
        )
        .await;
    wrong.assert_status(401);
    assert_eq!(wrong.error_code(), "invalid_two_factor_code");

    let accepted = code(&secret, 1);
    let done = browser
        .post(
            LOGIN_TWO_FACTOR,
            second_step(&token, json!({ "code": accepted })),
        )
        .await;
    done.assert_status(200);
    assert!(done.body["csrf_token"].is_string());
    browser.get("/api/v1/auth/me").await.assert_status(200);

    // The challenge is used up, and the same code can't be used again.
    let reused = browser
        .post(
            LOGIN_TWO_FACTOR,
            second_step(&token, json!({ "code": accepted })),
        )
        .await;
    assert_eq!(reused.error_code(), "login_challenge_expired");
    let other = app.client();
    let second = challenge(&other).await;
    let replay = other
        .post(
            LOGIN_TWO_FACTOR,
            second_step(&second, json!({ "code": accepted })),
        )
        .await;
    assert_eq!(
        replay.error_code(),
        "invalid_two_factor_code",
        "code replay"
    );

    app.forget_used_codes(user_id).await;
    other
        .post(
            LOGIN_TWO_FACTOR,
            second_step(&second, json!({ "code": code(&secret, 0) })),
        )
        .await
        .assert_status(200);
}

#[sqlx::test]
async fn a_recovery_code_works_once(db: PgPool) {
    let app = TestApp::new(db);
    let (user_id, setup_client) = app.logged_in("dev@example.com", Role::Developer).await;
    let (_, codes) = enable(&setup_client).await;

    let browser = app.client();
    let token = challenge(&browser).await;
    let typed = codes[0].to_uppercase().replace('-', " ");
    browser
        .post(
            LOGIN_TWO_FACTOR,
            second_step(&token, json!({ "recovery_code": typed })),
        )
        .await
        .assert_status(200);
    assert!(
        app.audit_actions(user_id)
            .await
            .contains(&"recovery_code_used".to_owned())
    );

    let again = app.client();
    let token = challenge(&again).await;
    let reused = again
        .post(
            LOGIN_TWO_FACTOR,
            second_step(&token, json!({ "recovery_code": codes[0] })),
        )
        .await;
    assert_eq!(reused.error_code(), "invalid_two_factor_code");
}

#[sqlx::test]
async fn wrong_codes_lock_the_account_and_challenges_expire(db: PgPool) {
    let app = TestApp::new(db);
    let (user_id, setup_client) = app.logged_in("dev@example.com", Role::Developer).await;
    let (secret, _) = enable(&setup_client).await;

    let expired = app.client();
    let token = challenge(&expired).await;
    sqlx::query!(
        "UPDATE auth.login_challenges SET created_at = now() - interval '10 minutes',
                                     expires_at = now() - interval '1 minute'"
    )
    .execute(&app.db)
    .await
    .unwrap();
    let late = expired
        .post(
            LOGIN_TWO_FACTOR,
            second_step(&token, json!({ "code": code(&secret, 1) })),
        )
        .await;
    assert_eq!(late.error_code(), "login_challenge_expired");

    let browser = app.client();
    let token = challenge(&browser).await;
    for _ in 0..5 {
        let wrong = browser
            .post(
                LOGIN_TWO_FACTOR,
                second_step(&token, json!({ "code": "000000" })),
            )
            .await;
        assert_eq!(wrong.error_code(), "invalid_two_factor_code");
    }
    let after = browser
        .post(
            LOGIN_TWO_FACTOR,
            second_step(&token, json!({ "code": code(&secret, 1) })),
        )
        .await;
    assert_eq!(
        after.error_code(),
        "login_challenge_expired",
        "attempts used up"
    );
    let locked = app.client().login("dev@example.com", PASSWORD).await;
    assert_eq!(locked.error_code(), "invalid_credentials", "account locked");
    assert!(
        app.audit_actions(user_id)
            .await
            .contains(&"account_locked".to_owned())
    );
}

#[sqlx::test]
async fn a_browser_challenge_cannot_be_finished_as_a_native_login(db: PgPool) {
    let app = TestApp::new(db);
    let (_, setup_client) = app.logged_in("dev@example.com", Role::Developer).await;
    let (secret, _) = enable(&setup_client).await;

    let browser = app.client();
    let token = challenge(&browser).await;
    let native = app
        .native()
        .post(
            TOKEN_TWO_FACTOR,
            second_step(&token, json!({ "code": code(&secret, 1) })),
            None,
        )
        .await;
    assert_eq!(native.error_code(), "login_challenge_expired");
}
