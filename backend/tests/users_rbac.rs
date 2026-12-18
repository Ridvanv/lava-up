//! Role-based access control: permission checks, role changes and the last-admin rule.

mod common;

use common::{TestApp, role_path};
use lava_up::users::model::Role;
use serde_json::json;
use sqlx::PgPool;

#[sqlx::test]
async fn endpoints_check_permissions_not_roles(db: PgPool) {
    let app = TestApp::new(db);
    let (developer_id, developer) = app.logged_in("dev@example.com", Role::Developer).await;
    let (_, manager) = app.logged_in("pm@example.com", Role::ProjectManager).await;
    let (_, owner) = app.logged_in("po@example.com", Role::ProductOwner).await;

    // users.view: admins, project managers and product owners.
    developer.get("/api/v1/users").await.assert_status(403);
    manager.get("/api/v1/users").await.assert_status(200);
    owner
        .get(&format!("/api/v1/users/{developer_id}"))
        .await
        .assert_status(200);

    // users.manage and audit.view: admins only.
    manager
        .put(&role_path(developer_id), json!({ "role": "admin" }))
        .await
        .assert_status(403);
    manager.get("/api/v1/audit-events").await.assert_status(403);
    app.client().get("/api/v1/users").await.assert_status(401);
}

#[sqlx::test]
async fn me_lists_the_permissions_of_the_role(db: PgPool) {
    let app = TestApp::new(db);
    let (_, developer) = app.logged_in("dev@example.com", Role::Developer).await;
    let me = developer.get("/api/v1/auth/me").await;
    me.assert_status(200);
    assert_eq!(me.body["email"], "dev@example.com");
    assert_eq!(
        me.body["permissions"],
        json!(["tasks.update_assigned", "work.view"])
    );
}

#[sqlx::test]
async fn role_change_applies_to_existing_sessions_and_is_audited(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let (developer_id, developer) = app.logged_in("dev@example.com", Role::Developer).await;
    // Warm the session cache with the old role.
    developer.get("/api/v1/users").await.assert_status(403);

    let response = admin
        .put(
            &role_path(developer_id),
            json!({ "role": "project_manager" }),
        )
        .await;
    response.assert_status(200);
    assert_eq!(response.body["role"], "project_manager");

    developer.get("/api/v1/users").await.assert_status(200);
    assert_eq!(app.audit_actions(developer_id).await, ["user_role_changed"]);

    // Setting the same role again changes nothing and records nothing.
    admin
        .put(
            &role_path(developer_id),
            json!({ "role": "project_manager" }),
        )
        .await
        .assert_status(200);
    assert_eq!(app.audit_actions(developer_id).await.len(), 1);
}

#[sqlx::test]
async fn admin_can_revoke_all_sessions_of_a_user(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let (developer_id, developer) = app.logged_in("dev@example.com", Role::Developer).await;
    developer.get("/api/v1/auth/me").await.assert_status(200);

    admin
        .delete(&format!("/api/v1/users/{developer_id}/sessions"))
        .await
        .assert_status(204);
    developer.get("/api/v1/auth/me").await.assert_status(401);
    developer
        .post("/api/v1/auth/refresh", json!({}))
        .await
        .assert_status(401);
    assert_eq!(app.audit_actions(developer_id).await, ["sessions_revoked"]);

    let unknown = uuid::Uuid::now_v7();
    admin
        .delete(&format!("/api/v1/users/{unknown}/sessions"))
        .await
        .assert_status(404);
}

#[sqlx::test]
async fn only_deactivated_users_can_be_reactivated(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let developer_id = app.create_user("dev@example.com", Role::Developer).await;

    let response = admin
        .post(
            &format!("/api/v1/users/{developer_id}/reactivate"),
            json!({}),
        )
        .await;
    response.assert_status(409);
    assert!(app.audit_actions(developer_id).await.is_empty());
}

#[sqlx::test]
async fn invalid_role_values_are_rejected(db: PgPool) {
    let app = TestApp::new(db);
    let (admin_id, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    admin
        .put(&role_path(admin_id), json!({ "role": "superuser" }))
        .await
        .assert_status(400);
}
