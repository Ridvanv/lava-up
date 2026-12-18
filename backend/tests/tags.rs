//! A workspace's tag list: defaults, creating on the fly, searching, tidying.

mod common;

use common::{
    TestApp,
    groups::join_workspace,
    tags::{create, names, tag, tags_of},
    workspaces,
};
use lava_up::users::model::Role;
use serde_json::json;
use sqlx::PgPool;

#[sqlx::test]
async fn new_workspaces_start_with_the_default_tags(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let workspace = workspaces::create(&admin, "Engineering").await;

    let list = admin.get(&tags_of(&workspace)).await;
    list.assert_status(200);
    assert_eq!(names(&list.body["items"]), ["Bug", "Feature", "Urgent"]);
    assert!(list.body["next_cursor"].is_null());
    assert_eq!(list.body["items"][0]["color"], "#ef4444");
    assert_eq!(list.body["items"][0]["workspace_id"], workspace.as_str());
    // The list is the workspace's; the workspace itself carries no tags yet.
    let details = admin.get(&format!("/api/v1/workspaces/{workspace}")).await;
    assert_eq!(details.body["tags"], json!([]));
}

#[sqlx::test]
async fn any_member_creates_tags_and_existing_names_are_reused(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let (developer_id, developer) = app.logged_in("dev@example.com", Role::Developer).await;
    let (_, outsider) = app.logged_in("outsider@example.com", Role::Developer).await;
    let workspace = workspaces::create(&admin, "Engineering").await;
    join_workspace(&admin, &workspace, developer_id).await;

    let created = developer
        .post(&tags_of(&workspace), json!({ "name": " Backend " }))
        .await;
    created.assert_status(201);
    assert_eq!(created.body["name"], "Backend");
    assert_eq!(created.body["color"], "#6b7280");

    // Same name in another case: the existing tag, unchanged.
    let again = developer
        .post(
            &tags_of(&workspace),
            json!({ "name": "BACKEND", "color": "#000000" }),
        )
        .await;
    again.assert_status(200);
    assert_eq!(again.body["id"], created.body["id"]);
    assert_eq!(again.body["color"], "#6b7280");

    let invalid = developer
        .post(
            &tags_of(&workspace),
            json!({ "name": "x".repeat(31), "color": "red" }),
        )
        .await;
    invalid.assert_status(422);
    let fields = &invalid.body["error"]["fields"];
    assert!(
        fields["name"].is_string() && fields["color"].is_string(),
        "{fields}"
    );

    outsider.get(&tags_of(&workspace)).await.assert_status(404);
    outsider
        .post(&tags_of(&workspace), json!({ "name": "Mine" }))
        .await
        .assert_status(404);
    let tag_id = created.body["id"].as_str().unwrap();
    outsider.get(&tag(tag_id)).await.assert_status(404);
    developer.get(&tag(tag_id)).await.assert_status(200);

    admin
        .post(
            &format!("/api/v1/workspaces/{workspace}/archive"),
            json!({}),
        )
        .await
        .assert_status(200);
    admin
        .post(&tags_of(&workspace), json!({ "name": "Late" }))
        .await
        .assert_status(409);
}

#[sqlx::test]
async fn pickers_search_names_literally_and_ignoring_case(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let workspace = workspaces::create(&admin, "Engineering").await;
    for name in ["Backend", "Frontend", "100% done", "snake_case"] {
        create(&admin, &workspace, name).await;
    }
    let search = |query: &str| format!("{}?q={query}", tags_of(&workspace));

    assert_eq!(
        names(&admin.get(&search("END")).await.body["items"]),
        ["Backend", "Frontend"]
    );
    assert_eq!(
        names(&admin.get(&search("%25")).await.body["items"]),
        ["100% done"]
    );
    assert_eq!(
        names(&admin.get(&search("e_c")).await.body["items"]),
        ["snake_case"]
    );
    admin.get(&search(&"x".repeat(31))).await.assert_status(422);
}

#[sqlx::test]
async fn only_admins_rename_recolor_and_delete_tags(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let (manager_id, manager) = app.logged_in("pm@example.com", Role::ProjectManager).await;
    let workspace = workspaces::create(&admin, "Engineering").await;
    join_workspace(&admin, &workspace, manager_id).await;
    let bug = create(&admin, &workspace, "Bug").await;

    manager
        .patch(&tag(&bug), json!({ "name": "Defect" }))
        .await
        .assert_status(403);
    manager.delete(&tag(&bug)).await.assert_status(403);

    let renamed = admin
        .patch(&tag(&bug), json!({ "name": "Defect", "color": "#AA0000" }))
        .await;
    renamed.assert_status(200);
    assert_eq!(renamed.body["name"], "Defect");
    assert_eq!(renamed.body["color"], "#aa0000");
    admin
        .patch(&tag(&bug), json!({ "name": "feature" }))
        .await
        .assert_status(409);

    admin.delete(&tag(&bug)).await.assert_status(204);
    admin.get(&tag(&bug)).await.assert_status(404);
    assert_eq!(
        names(&admin.get(&tags_of(&workspace)).await.body["items"]),
        ["Feature", "Urgent"]
    );
}

#[sqlx::test]
async fn concurrent_creates_with_one_name_return_one_tag(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let workspace = workspaces::create(&admin, "Engineering").await;
    let path = tags_of(&workspace);

    let (first, second) = tokio::join!(
        admin.post(&path, json!({ "name": "Backend" })),
        admin.post(&path, json!({ "name": "backend" })),
    );
    let mut statuses = [first.status, second.status];
    statuses.sort_unstable();
    assert_eq!(statuses, [200, 201]);
    assert_eq!(first.body["id"], second.body["id"]);
}
