//! Putting tags on workspaces and groups, the overview filter, and the limits.

mod common;

use common::{
    TestApp,
    groups::{self, groups_of, join_group, join_workspace},
    tags::{create, names, on_group, on_workspace, tag, tags_of},
    workspaces,
};
use lava_up::users::model::Role;
use serde_json::json;
use sqlx::PgPool;

#[sqlx::test]
async fn admins_tag_workspaces_with_their_own_tags(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let (developer_id, developer) = app.logged_in("dev@example.com", Role::Developer).await;
    let engineering = workspaces::create(&admin, "Engineering").await;
    let marketing = workspaces::create(&admin, "Marketing").await;
    join_workspace(&admin, &engineering, developer_id).await;
    let urgent = create(&admin, &engineering, "Urgent").await;
    let bug = create(&admin, &engineering, "Bug").await;
    let foreign = create(&admin, &marketing, "Campaign").await;

    for tag_id in [&urgent, &bug, &urgent] {
        admin
            .put(&on_workspace(&engineering, tag_id), json!({}))
            .await
            .assert_status(204);
    }
    let details = developer
        .get(&format!("/api/v1/workspaces/{engineering}"))
        .await;
    assert_eq!(names(&details.body["tags"]), ["Bug", "Urgent"]);
    let listed = developer.get("/api/v1/workspaces").await;
    assert_eq!(names(&listed.body["items"][0]["tags"]), ["Bug", "Urgent"]);

    admin
        .put(&on_workspace(&engineering, &foreign), json!({}))
        .await
        .assert_status(404);
    developer
        .put(&on_workspace(&engineering, &bug), json!({}))
        .await
        .assert_status(403);

    admin
        .delete(&on_workspace(&engineering, &bug))
        .await
        .assert_status(204);
    admin
        .delete(&on_workspace(&engineering, &bug))
        .await
        .assert_status(404);
    // Deleting a tag takes it off everything.
    admin.delete(&tag(&urgent)).await.assert_status(204);
    let details = admin
        .get(&format!("/api/v1/workspaces/{engineering}"))
        .await;
    assert_eq!(details.body["tags"], json!([]));
}

#[sqlx::test]
async fn group_managers_tag_groups_and_the_overview_filters_by_tag(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let (manager_id, manager) = app.logged_in("pm@example.com", Role::ProjectManager).await;
    let (developer_id, developer) = app.logged_in("dev@example.com", Role::Developer).await;
    let workspace = workspaces::create(&admin, "Engineering").await;
    let marketing = workspaces::create(&admin, "Marketing").await;
    join_workspace(&admin, &workspace, manager_id).await;
    join_workspace(&admin, &workspace, developer_id).await;
    let backend = groups::create(&manager, &workspace, "Backend").await;
    let frontend = groups::create(&manager, &workspace, "Frontend").await;
    join_group(&manager, &backend, developer_id).await;
    // A tag created on the fly by a developer is usable by everyone.
    let api = create(&developer, &workspace, "API").await;
    let foreign = create(&admin, &marketing, "Campaign").await;

    manager
        .put(&on_group(&backend, &api), json!({}))
        .await
        .assert_status(204);
    let details = developer.get(&format!("/api/v1/groups/{backend}")).await;
    assert_eq!(names(&details.body["tags"]), ["API"]);

    let filtered = manager
        .get(&format!("{}?tag_id={api}", groups_of(&workspace)))
        .await;
    filtered.assert_status(200);
    let ids: Vec<&str> = filtered.body["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|group| group["id"].as_str().unwrap())
        .collect();
    assert_eq!(ids, [backend.as_str()]);
    assert_eq!(
        manager.get(&groups_of(&workspace)).await.body["items"][1]["id"],
        frontend.as_str()
    );

    developer
        .put(&on_group(&backend, &api), json!({}))
        .await
        .assert_status(403);
    manager
        .put(&on_group(&backend, &foreign), json!({}))
        .await
        .assert_status(404);
    manager
        .post(&format!("/api/v1/groups/{backend}/archive"), json!({}))
        .await
        .assert_status(200);
    admin
        .delete(&on_group(&backend, &api))
        .await
        .assert_status(409);
}

#[sqlx::test]
async fn an_item_carries_at_most_twenty_tags(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let workspace = workspaces::create(&admin, "Engineering").await;
    let group = groups::create(&admin, &workspace, "Backend").await;
    for number in 1..=20 {
        let tag_id = create(&admin, &workspace, &format!("Tag {number}")).await;
        admin
            .put(&on_group(&group, &tag_id), json!({}))
            .await
            .assert_status(204);
    }
    let one_more = create(&admin, &workspace, "Tag 21").await;
    let response = admin.put(&on_group(&group, &one_more), json!({})).await;
    response.assert_status(409);
    let details = admin.get(&format!("/api/v1/groups/{group}")).await;
    assert_eq!(details.body["tags"].as_array().unwrap().len(), 20);
    // The list itself keeps growing until its own limit (200).
    assert_eq!(
        admin.get(&tags_of(&workspace)).await.body["items"]
            .as_array()
            .unwrap()
            .len(),
        24
    );
}

#[sqlx::test]
async fn the_database_keeps_tags_inside_their_workspace(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let engineering = workspaces::create(&admin, "Engineering").await;
    let marketing = workspaces::create(&admin, "Marketing").await;
    let group = groups::create(&admin, &engineering, "Backend").await;
    let foreign = create(&admin, &marketing, "Campaign").await;
    let [engineering, group, foreign] =
        [engineering, group, foreign].map(|id| uuid::Uuid::parse_str(&id).unwrap());

    let on_group = sqlx::query!(
        "INSERT INTO workspaces.group_tags (group_id, workspace_id, tag_id) VALUES ($1, $2, $3)",
        group,
        engineering,
        foreign,
    )
    .execute(&app.db)
    .await;
    assert!(on_group.is_err(), "a group got another workspace's tag");
    let on_workspace = sqlx::query!(
        "INSERT INTO workspaces.workspace_tags (workspace_id, tag_id) VALUES ($1, $2)",
        engineering,
        foreign,
    )
    .execute(&app.db)
    .await;
    assert!(
        on_workspace.is_err(),
        "a workspace got another workspace's tag"
    );
}
