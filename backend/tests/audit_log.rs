//! Security audit log: what gets recorded, who can read it, and that it is append-only.

mod common;

use common::{PASSWORD, TestApp};
use lava_up::users::model::Role;
use serde_json::json;
use sqlx::PgPool;

#[sqlx::test]
async fn admin_actions_are_recorded_with_actor_and_details(db: PgPool) {
    let app = TestApp::new(db);
    let (admin_id, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let invited = admin
        .post(
            "/api/v1/users",
            json!({ "email": "new@example.com", "display_name": "New", "role": "developer" }),
        )
        .await;
    let new_id = invited.body["id"].as_str().unwrap().to_owned();
    admin
        .post(&format!("/api/v1/users/{new_id}/deactivate"), json!({}))
        .await
        .assert_status(200);

    let log = admin
        .get(&format!("/api/v1/audit-events?user_id={new_id}"))
        .await;
    log.assert_status(200);
    let events = log.body["items"].as_array().unwrap();
    let actions: Vec<&str> = events
        .iter()
        .map(|event| event["action"].as_str().unwrap())
        .collect();
    assert_eq!(
        actions,
        ["user_deactivated", "user_invited"],
        "newest first"
    );
    assert_eq!(events[1]["actor_id"], admin_id.to_string());
    assert_eq!(events[1]["details"]["role"], "developer");

    let filtered = admin.get("/api/v1/audit-events?action=user_invited").await;
    assert_eq!(filtered.body["items"].as_array().unwrap().len(), 1);
}

#[sqlx::test]
async fn lockouts_password_changes_and_token_reuse_are_recorded(db: PgPool) {
    let app = TestApp::new(db);
    let (user_id, client) = app.logged_in("dev@example.com", Role::Developer).await;

    client
        .post(
            "/api/v1/auth/password/change",
            json!({ "current_password": PASSWORD, "new_password": "another long password" }),
        )
        .await
        .assert_status(204);

    let old_refresh = client.cookie("lavaup_refresh").unwrap();
    let old_csrf = client.cookie("lavaup_csrf").unwrap();
    client
        .post("/api/v1/auth/refresh", json!({}))
        .await
        .assert_status(200);
    sqlx::query!(
        "UPDATE auth.sessions SET revoked_at = now() - interval '1 minute' WHERE replaced_by IS NOT NULL"
    )
    .execute(&app.db)
    .await
    .unwrap();
    client.set_cookie("lavaup_refresh", &old_refresh);
    client.set_cookie("lavaup_csrf", &old_csrf);
    client
        .post("/api/v1/auth/refresh", json!({}))
        .await
        .assert_status(401);

    let attacker = app.client();
    for _ in 0..5 {
        attacker
            .login("dev@example.com", "wrong password!!")
            .await
            .assert_status(401);
    }

    assert_eq!(
        app.audit_actions(user_id).await,
        ["password_changed", "refresh_token_reused", "account_locked"]
    );
}

#[sqlx::test]
async fn only_admins_can_read_the_log_and_it_is_append_only(db: PgPool) {
    let app = TestApp::new(db);
    let (_, developer) = app.logged_in("dev@example.com", Role::Developer).await;
    developer
        .get("/api/v1/audit-events")
        .await
        .assert_status(403);
    developer
        .post("/api/v1/auth/logout-all", json!({}))
        .await
        .assert_status(204);

    let update = sqlx::query!("UPDATE ops.audit_events SET details = '{}'")
        .execute(&app.db)
        .await;
    assert!(update.is_err(), "updates are rejected");
    let delete = sqlx::query!("DELETE FROM ops.audit_events")
        .execute(&app.db)
        .await;
    assert!(delete.is_err(), "deletes are rejected");
}
