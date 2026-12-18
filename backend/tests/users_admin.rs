//! Invitations, activation and account deactivation (admin only).

mod common;

use common::{PASSWORD, TestApp};
use lava_up::users::model::Role;
use serde_json::json;
use sqlx::PgPool;

const NEW_PASSWORD: &str = "my first real password";

fn invite_body(email: &str) -> serde_json::Value {
    json!({ "email": email, "display_name": "New Person", "role": "developer" })
}

#[sqlx::test]
async fn invited_user_activates_and_logs_in(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;

    let response = admin
        .post("/api/v1/users", invite_body("New@Example.com"))
        .await;
    response.assert_status(201);
    assert_eq!(response.body["status"], "invited");
    assert_eq!(response.body["email"], "new@example.com");

    let newcomer = app.client();
    newcomer
        .login("new@example.com", NEW_PASSWORD)
        .await
        .assert_status(401);

    let token = app.emailed_token("new@example.com");
    let email = app.mailer.last_to("new@example.com").unwrap();
    assert!(
        email.html.contains(&token),
        "HTML part carries the same link"
    );
    assert!(email.html.contains("Hello New Person,"));
    newcomer
        .post(
            "/api/v1/auth/activate",
            json!({ "token": token, "password": NEW_PASSWORD }),
        )
        .await
        .assert_status(204);
    let login = newcomer.login("new@example.com", NEW_PASSWORD).await;
    login.assert_status(200);
    assert_eq!(login.body["user"]["status"], "active");
}

#[sqlx::test]
async fn only_admins_can_invite(db: PgPool) {
    let app = TestApp::new(db);
    app.client()
        .post("/api/v1/users", invite_body("a@example.com"))
        .await
        .assert_status(401);
    let (_, developer) = app.logged_in("dev@example.com", Role::Developer).await;
    let response = developer
        .post("/api/v1/users", invite_body("a@example.com"))
        .await;
    response.assert_status(403);
    assert_eq!(response.error_code(), "forbidden");
}

#[sqlx::test]
async fn invite_validates_input_and_rejects_duplicates(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;

    let invalid = admin
        .post(
            "/api/v1/users",
            json!({ "email": "nope", "display_name": " ", "role": "developer" }),
        )
        .await;
    invalid.assert_status(422);
    let fields = &invalid.body["error"]["fields"];
    assert!(fields["email"].is_string() && fields["display_name"].is_string());

    let dup = admin
        .post("/api/v1/users", invite_body("ADMIN@example.com"))
        .await;
    dup.assert_status(409);
}

#[sqlx::test]
async fn resending_an_invitation_invalidates_the_old_link(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let response = admin
        .post("/api/v1/users", invite_body("new@example.com"))
        .await;
    let id = response.body["id"].as_str().unwrap().to_owned();
    let first = app.emailed_token("new@example.com");

    admin
        .post(&format!("/api/v1/users/{id}/invitation"), json!({}))
        .await
        .assert_status(200);
    let second = app.emailed_token("new@example.com");
    assert_ne!(first, second);

    let client = app.client();
    client
        .post(
            "/api/v1/auth/activate",
            json!({ "token": first, "password": NEW_PASSWORD }),
        )
        .await
        .assert_status(400);
    client
        .post(
            "/api/v1/auth/activate",
            json!({ "token": second, "password": NEW_PASSWORD }),
        )
        .await
        .assert_status(204);
}

#[sqlx::test]
async fn deactivation_blocks_login_and_ends_sessions(db: PgPool) {
    let app = TestApp::new(db);
    let (admin_id, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let (dev_id, dev) = app.logged_in("dev@example.com", Role::Developer).await;

    let response = admin
        .post(&format!("/api/v1/users/{dev_id}/deactivate"), json!({}))
        .await;
    response.assert_status(200);
    assert_eq!(response.body["status"], "deactivated");
    dev.get("/api/v1/auth/me").await.assert_status(401);
    app.client()
        .login("dev@example.com", PASSWORD)
        .await
        .assert_status(401);

    let own = admin
        .post(&format!("/api/v1/users/{admin_id}/deactivate"), json!({}))
        .await;
    own.assert_status(409);

    admin
        .post(&format!("/api/v1/users/{dev_id}/reactivate"), json!({}))
        .await
        .assert_status(200);
    app.client()
        .login("dev@example.com", PASSWORD)
        .await
        .assert_status(200);
}

#[sqlx::test]
async fn unknown_user_ids_return_404(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let id = uuid::Uuid::now_v7();
    admin
        .post(&format!("/api/v1/users/{id}/deactivate"), json!({}))
        .await
        .assert_status(404);
}
