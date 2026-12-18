//! Group membership: only workspace members can join, changes are audited,
//! and leaving the workspace means leaving its groups.

mod common;

use common::{
    TestApp,
    groups::{create, group, group_member, join_group, join_workspace},
    workspaces,
};
use lava_up::users::model::Role;
use serde_json::json;
use sqlx::PgPool;

#[sqlx::test]
async fn members_are_added_once_listed_and_removed_with_audit(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let developer_id = app.create_user("dev@example.com", Role::Developer).await;
    let workspace = workspaces::create(&admin, "Engineering").await;
    join_workspace(&admin, &workspace, developer_id).await;
    let id = create(&admin, &workspace, "Backend").await;
    let member_path = group_member(&id, developer_id);

    admin.put(&member_path, json!({})).await.assert_status(204);
    admin.put(&member_path, json!({})).await.assert_status(204);

    let members = admin.get(&format!("{}/members", group(&id))).await;
    members.assert_status(200);
    let items = members.body["items"].as_array().unwrap();
    assert_eq!(items.len(), 1);
    assert_eq!(items[0]["email"], "dev@example.com");
    assert_eq!(items[0]["role"], "developer");
    assert_eq!(admin.get(&group(&id)).await.body["member_count"], 1);

    admin.delete(&member_path).await.assert_status(204);
    admin.delete(&member_path).await.assert_status(404);
    assert_eq!(
        app.audit_actions(developer_id).await,
        [
            "workspace_member_added",
            "group_member_added",
            "group_member_removed"
        ]
    );
    let group_events = admin
        .get(&format!("/api/v1/audit-events?group_id={id}"))
        .await;
    group_events.assert_status(200);
    let actions: Vec<&str> = group_events.body["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|event| event["action"].as_str().unwrap())
        .collect();
    assert_eq!(
        actions,
        [
            "group_member_removed",
            "group_member_added",
            "group_created"
        ]
    );
    assert_eq!(
        group_events.body["items"][0]["workspace_id"],
        workspace.as_str()
    );
}

#[sqlx::test]
async fn only_active_workspace_members_can_join(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let outsider_id = app
        .create_user("outsider@example.com", Role::Developer)
        .await;
    let deactivated_id = app.create_user("gone@example.com", Role::Developer).await;
    let workspace = workspaces::create(&admin, "Engineering").await;
    join_workspace(&admin, &workspace, deactivated_id).await;
    let id = create(&admin, &workspace, "Backend").await;

    let outsider = admin.put(&group_member(&id, outsider_id), json!({})).await;
    outsider.assert_status(409);
    assert_eq!(outsider.error_code(), "conflict");

    admin
        .post(
            &format!("/api/v1/users/{deactivated_id}/deactivate"),
            json!({}),
        )
        .await
        .assert_status(200);
    admin
        .put(&group_member(&id, deactivated_id), json!({}))
        .await
        .assert_status(409);
    admin
        .put(&group_member(&id, uuid::Uuid::now_v7()), json!({}))
        .await
        .assert_status(404);

    admin
        .post(&format!("{}/archive", group(&id)), json!({}))
        .await
        .assert_status(200);
    let member_id = app.create_user("new@example.com", Role::Developer).await;
    join_workspace(&admin, &workspace, member_id).await;
    admin
        .put(&group_member(&id, member_id), json!({}))
        .await
        .assert_status(409);
}

#[sqlx::test]
async fn leaving_the_workspace_removes_the_user_from_its_groups(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let (member_id, member) = app.logged_in("member@example.com", Role::Developer).await;
    let engineering = workspaces::create(&admin, "Engineering").await;
    let marketing = workspaces::create(&admin, "Marketing").await;
    join_workspace(&admin, &engineering, member_id).await;
    join_workspace(&admin, &marketing, member_id).await;
    let backend = create(&admin, &engineering, "Backend").await;
    let frontend = create(&admin, &engineering, "Frontend").await;
    let growth = create(&admin, &marketing, "Growth").await;
    for id in [&backend, &frontend, &growth] {
        join_group(&admin, id, member_id).await;
    }

    admin
        .delete(&format!(
            "/api/v1/workspaces/{engineering}/members/{member_id}"
        ))
        .await
        .assert_status(204);
    for id in [&backend, &frontend] {
        assert_eq!(admin.get(&group(id)).await.body["member_count"], 0);
        member.get(&group(id)).await.assert_status(404);
    }
    // Groups of other workspaces are untouched.
    member.get(&group(&growth)).await.assert_status(200);

    // Rejoining the workspace does not bring group memberships back.
    join_workspace(&admin, &engineering, member_id).await;
    member.get(&group(&backend)).await.assert_status(404);
}

#[sqlx::test]
async fn the_database_rejects_members_from_outside_the_workspace(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let outsider_id = app
        .create_user("outsider@example.com", Role::Developer)
        .await;
    let workspace = workspaces::create(&admin, "Engineering").await;
    let id = create(&admin, &workspace, "Backend").await;
    let workspace_id = uuid::Uuid::parse_str(&workspace).unwrap();
    let group_id = uuid::Uuid::parse_str(&id).unwrap();

    let inserted = sqlx::query!(
        "INSERT INTO workspaces.group_members (group_id, workspace_id, user_id) VALUES ($1, $2, $3)",
        group_id,
        workspace_id,
        outsider_id,
    )
    .execute(&app.db)
    .await;
    assert!(inserted.is_err(), "a non-member was inserted");

    // A membership must also point at the group's own workspace.
    let other_workspace = workspaces::create(&admin, "Marketing").await;
    let other_workspace_id = uuid::Uuid::parse_str(&other_workspace).unwrap();
    join_workspace(&admin, &other_workspace, outsider_id).await;
    let mismatched = sqlx::query!(
        "INSERT INTO workspaces.group_members (group_id, workspace_id, user_id) VALUES ($1, $2, $3)",
        group_id,
        other_workspace_id,
        outsider_id,
    )
    .execute(&app.db)
    .await;
    assert!(mismatched.is_err(), "a membership crossed workspaces");
}
