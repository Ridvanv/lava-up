//! Workspaces: admin management, visibility for members, archiving and naming rules.

mod common;

use common::{
    TestApp,
    workspaces::{WORKSPACES, create, names},
};
use lava_up::users::model::Role;
use serde_json::json;
use sqlx::PgPool;

#[sqlx::test]
async fn admins_create_edit_and_audit_workspaces(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;

    let created = admin
        .post(
            WORKSPACES,
            json!({ "name": "  Engineering ", "description": "All product work" }),
        )
        .await;
    created.assert_status(201);
    assert_eq!(created.body["name"], "Engineering");
    let id = created.body["id"].as_str().unwrap().to_owned();

    let renamed = admin
        .patch(
            &format!("{WORKSPACES}/{id}"),
            json!({ "name": "Platform", "description": null }),
        )
        .await;
    renamed.assert_status(200);
    assert_eq!(renamed.body["name"], "Platform");
    assert!(renamed.body["description"].is_null(), "null clears it");

    let unchanged = admin
        .patch(&format!("{WORKSPACES}/{id}"), json!({ "name": "Platform" }))
        .await;
    unchanged.assert_status(200);

    let log = admin
        .get(&format!("/api/v1/audit-events?workspace_id={id}"))
        .await;
    let actions: Vec<&str> = log.body["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|event| event["action"].as_str().unwrap())
        .collect();
    assert_eq!(actions, ["workspace_updated", "workspace_created"]);
}

#[sqlx::test]
async fn members_only_see_their_own_workspaces(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let (manager_id, manager) = app.logged_in("pm@example.com", Role::ProjectManager).await;
    let mine = create(&admin, "Mine").await;
    let other = create(&admin, "Other").await;

    manager.get(WORKSPACES).await.assert_status(200);
    assert!(names(&manager.get(WORKSPACES).await.body).is_empty());
    manager
        .get(&format!("{WORKSPACES}/{other}"))
        .await
        .assert_status(404);

    admin
        .put(
            &format!("{WORKSPACES}/{mine}/members/{manager_id}"),
            json!({}),
        )
        .await
        .assert_status(204);
    assert_eq!(names(&manager.get(WORKSPACES).await.body), ["Mine"]);
    manager
        .get(&format!("{WORKSPACES}/{mine}"))
        .await
        .assert_status(200);
    manager
        .get(&format!("{WORKSPACES}/{other}"))
        .await
        .assert_status(404);
    assert_eq!(names(&admin.get(WORKSPACES).await.body), ["Mine", "Other"]);
}

#[sqlx::test]
async fn only_admins_can_change_workspaces(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let (manager_id, manager) = app.logged_in("pm@example.com", Role::ProjectManager).await;
    let id = create(&admin, "Engineering").await;
    admin
        .put(
            &format!("{WORKSPACES}/{id}/members/{manager_id}"),
            json!({}),
        )
        .await
        .assert_status(204);

    manager
        .post(WORKSPACES, json!({ "name": "Shadow" }))
        .await
        .assert_status(403);
    manager
        .patch(
            &format!("{WORKSPACES}/{id}"),
            json!({ "name": "Taken over" }),
        )
        .await
        .assert_status(403);
    manager
        .post(&format!("{WORKSPACES}/{id}/archive"), json!({}))
        .await
        .assert_status(403);
    manager
        .put(
            &format!("{WORKSPACES}/{id}/members/{manager_id}"),
            json!({}),
        )
        .await
        .assert_status(403);
    app.client().get(WORKSPACES).await.assert_status(401);
}

#[sqlx::test]
async fn invalid_input_is_rejected(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let invalid = admin
        .post(
            WORKSPACES,
            json!({ "name": "  ", "description": "x".repeat(1001) }),
        )
        .await;
    invalid.assert_status(422);
    let fields = &invalid.body["error"]["fields"];
    assert!(fields["name"].is_string() && fields["description"].is_string());
    admin
        .post(WORKSPACES, json!({ "name": "Ok", "owner": "me" }))
        .await
        .assert_status(400);
}
