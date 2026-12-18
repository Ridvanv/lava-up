//! Creating, viewing, editing, archiving and restoring groups.

mod common;

use common::{
    TestApp,
    groups::{create, group, groups_of},
    workspaces::{self, names},
};
use lava_up::users::model::Role;
use serde_json::json;
use sqlx::PgPool;

#[sqlx::test]
async fn admins_create_view_and_edit_groups(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let workspace = workspaces::create(&admin, "Engineering").await;

    let created = admin
        .post(
            &groups_of(&workspace),
            json!({ "name": "  Backend ", "key": " web ", "description": "Owns the API" }),
        )
        .await;
    created.assert_status(201);
    assert_eq!(created.body["name"], "Backend");
    assert_eq!(created.body["key"], "WEB");
    assert_eq!(created.body["workspace_id"], workspace.as_str());
    // Admins see every group without being members.
    assert_eq!(created.body["member_count"], 0);
    let id = created.body["id"].as_str().unwrap().to_owned();

    let details = admin.get(&group(&id)).await;
    details.assert_status(200);
    assert_eq!(details.body["description"], "Owns the API");

    let renamed = admin
        .patch(
            &group(&id),
            json!({ "name": "Platform", "description": null }),
        )
        .await;
    renamed.assert_status(200);
    assert_eq!(renamed.body["name"], "Platform");
    assert!(renamed.body["description"].is_null());

    create(&admin, &workspace, "Design").await;
    let overview = admin.get(&groups_of(&workspace)).await;
    overview.assert_status(200);
    assert_eq!(names(&overview.body), ["Platform", "Design"]);
}

#[sqlx::test]
async fn invalid_input_is_rejected_with_field_errors(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let workspace = workspaces::create(&admin, "Engineering").await;

    let invalid = admin
        .post(
            &groups_of(&workspace),
            json!({ "name": " ", "key": "1X", "description": "x".repeat(1001) }),
        )
        .await;
    invalid.assert_status(422);
    let fields = &invalid.body["error"]["fields"];
    assert!(fields["name"].is_string(), "{fields}");
    assert!(fields["key"].is_string(), "{fields}");
    assert!(fields["description"].is_string(), "{fields}");

    admin
        .post(
            &groups_of(&workspace),
            json!({ "name": "Ok", "color": "red" }),
        )
        .await
        .assert_status(400);
    let unknown_workspace = groups_of(&uuid::Uuid::now_v7().to_string());
    admin
        .post(&unknown_workspace, json!({ "name": "Ok", "key": "OK" }))
        .await
        .assert_status(404);
    admin
        .get(&format!("{}?limit=0", groups_of(&workspace)))
        .await
        .assert_status(422);
}

#[sqlx::test]
async fn archiving_hides_a_group_until_an_admin_restores_it(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let (manager_id, manager) = app.logged_in("pm@example.com", Role::ProjectManager).await;
    let workspace = workspaces::create(&admin, "Engineering").await;
    common::groups::join_workspace(&admin, &workspace, manager_id).await;
    let id = create(&manager, &workspace, "Backend").await;

    let archived = manager
        .post(&format!("{}/archive", group(&id)), json!({}))
        .await;
    archived.assert_status(200);
    assert!(archived.body["archived_at"].is_string());
    manager.get(&group(&id)).await.assert_status(404);
    assert!(names(&manager.get(&groups_of(&workspace)).await.body).is_empty());
    admin
        .patch(&group(&id), json!({ "name": "Renamed" }))
        .await
        .assert_status(409);
    let archived_list = admin
        .get(&format!("{}?archived=true", groups_of(&workspace)))
        .await;
    assert_eq!(names(&archived_list.body), ["Backend"]);
    // Only admins can still reach it, so only they can restore it.
    manager
        .post(&format!("{}/restore", group(&id)), json!({}))
        .await
        .assert_status(404);

    admin
        .post(&format!("{}/restore", group(&id)), json!({}))
        .await
        .assert_status(200);
    manager.get(&group(&id)).await.assert_status(200);
}

#[sqlx::test]
async fn groups_work_with_bearer_tokens(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let manager_id = app
        .create_user("pm@example.com", Role::ProjectManager)
        .await;
    let workspace = workspaces::create(&admin, "Engineering").await;
    common::groups::join_workspace(&admin, &workspace, manager_id).await;

    let native = app.native();
    let token = &native.login("pm@example.com").await["access_token"];
    let token = token.as_str().unwrap();
    let created = native
        .post(
            &groups_of(&workspace),
            json!({ "name": "Backend", "key": "BE" }),
            Some(token),
        )
        .await;
    created.assert_status(201);
    let id = created.body["id"].as_str().unwrap();
    native.get(&group(id), token).await.assert_status(200);
    let overview = native.get(&groups_of(&workspace), token).await;
    assert_eq!(names(&overview.body), ["Backend"]);
}
