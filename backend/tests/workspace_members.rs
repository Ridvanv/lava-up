//! Workspace membership: adding, listing and removing members.

mod common;

use common::TestApp;
use lava_up::users::model::Role;
use serde_json::json;
use sqlx::PgPool;

#[sqlx::test]
async fn admins_manage_members_and_changes_are_audited_once(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let developer_id = app.create_user("dev@example.com", Role::Developer).await;
    let created = admin
        .post("/api/v1/workspaces", json!({ "name": "Engineering" }))
        .await;
    let id = created.body["id"].as_str().unwrap().to_owned();
    let member_path = format!("/api/v1/workspaces/{id}/members/{developer_id}");

    admin.put(&member_path, json!({})).await.assert_status(204);
    admin.put(&member_path, json!({})).await.assert_status(204);

    let members = admin.get(&format!("/api/v1/workspaces/{id}/members")).await;
    members.assert_status(200);
    let items = members.body["items"].as_array().unwrap();
    assert_eq!(items.len(), 1);
    assert_eq!(items[0]["email"], "dev@example.com");
    assert_eq!(items[0]["role"], "developer");

    admin.delete(&member_path).await.assert_status(204);
    admin.delete(&member_path).await.assert_status(404);
    assert_eq!(
        app.audit_actions(developer_id).await,
        ["workspace_member_added", "workspace_member_removed"]
    );
}

#[sqlx::test]
async fn deactivated_users_and_archived_workspaces_cannot_gain_members(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let developer_id = app.create_user("dev@example.com", Role::Developer).await;
    let created = admin
        .post("/api/v1/workspaces", json!({ "name": "Engineering" }))
        .await;
    let id = created.body["id"].as_str().unwrap().to_owned();

    admin
        .post(
            &format!("/api/v1/users/{developer_id}/deactivate"),
            json!({}),
        )
        .await
        .assert_status(200);
    admin
        .put(
            &format!("/api/v1/workspaces/{id}/members/{developer_id}"),
            json!({}),
        )
        .await
        .assert_status(409);

    let unknown_user = uuid::Uuid::now_v7();
    admin
        .put(
            &format!("/api/v1/workspaces/{id}/members/{unknown_user}"),
            json!({}),
        )
        .await
        .assert_status(404);

    let invited_id = app.create_user("other@example.com", Role::Developer).await;
    admin
        .post(&format!("/api/v1/workspaces/{id}/archive"), json!({}))
        .await
        .assert_status(200);
    admin
        .put(
            &format!("/api/v1/workspaces/{id}/members/{invited_id}"),
            json!({}),
        )
        .await
        .assert_status(409);
}

#[sqlx::test]
async fn members_can_list_members_but_outsiders_cannot(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let (member_id, member) = app.logged_in("member@example.com", Role::Developer).await;
    let (_, outsider) = app.logged_in("outsider@example.com", Role::Developer).await;
    let created = admin
        .post("/api/v1/workspaces", json!({ "name": "Engineering" }))
        .await;
    let id = created.body["id"].as_str().unwrap().to_owned();
    admin
        .put(
            &format!("/api/v1/workspaces/{id}/members/{member_id}"),
            json!({}),
        )
        .await
        .assert_status(204);

    member
        .get(&format!("/api/v1/workspaces/{id}/members"))
        .await
        .assert_status(200);
    outsider
        .get(&format!("/api/v1/workspaces/{id}/members"))
        .await
        .assert_status(404);
}
