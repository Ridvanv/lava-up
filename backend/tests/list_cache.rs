//! Tag, status and custom field lists are served from the cache, dropped on
//! every change, and still work when the cache is down.

mod common;

use common::{
    TestApp,
    fields::{create, fields_of, names as field_names},
    statuses::{self, id_of, status, statuses_of},
    tags::{names, tags_of},
    tasks::Board,
    workspaces,
};
use lava_up::users::model::Role;
use serde_json::json;
use sqlx::PgPool;

#[sqlx::test]
async fn tag_lists_are_cached_until_a_tag_changes(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let workspace = workspaces::create(&admin, "Engineering").await;
    let workspace_id = uuid::Uuid::parse_str(&workspace).unwrap();
    admin.get(&tags_of(&workspace)).await.assert_status(200);

    // Written behind the API's back: the cached list does not see it yet.
    sqlx::query!(
        "INSERT INTO workspaces.tags (workspace_id, name, color) VALUES ($1, 'Hidden', '#000000')",
        workspace_id
    )
    .execute(&app.db)
    .await
    .unwrap();
    let cached = admin.get(&tags_of(&workspace)).await;
    assert_eq!(names(&cached.body["items"]), ["Bug", "Feature", "Urgent"]);

    // Any change through the API drops the entry.
    admin
        .post(&tags_of(&workspace), json!({ "name": "Backend" }))
        .await
        .assert_status(201);
    let fresh = admin.get(&tags_of(&workspace)).await;
    assert_eq!(
        names(&fresh.body["items"]),
        ["Backend", "Bug", "Feature", "Hidden", "Urgent"]
    );
    // Searching filters the cached list.
    let search = admin.get(&format!("{}?q=bu", tags_of(&workspace))).await;
    assert_eq!(names(&search.body["items"]), ["Bug"]);
}

#[sqlx::test]
async fn status_lists_are_cached_until_the_workflow_changes(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let group_id = statuses::group(&admin).await;
    let listed = statuses::list(&admin, &group_id).await;
    let to_do = id_of(&listed, "To Do").to_owned();

    let to_do_id = uuid::Uuid::parse_str(&to_do).unwrap();
    sqlx::query!(
        "UPDATE workspaces.statuses SET name = 'Renamed in SQL' WHERE id = $1",
        to_do_id
    )
    .execute(&app.db)
    .await
    .unwrap();
    assert_eq!(statuses::list(&admin, &group_id).await[0]["name"], "To Do");

    let done = id_of(&listed, "Done").to_owned();
    admin
        .patch(&status(&done), json!({ "color": "#000000" }))
        .await
        .assert_status(200);
    assert_eq!(
        statuses::list(&admin, &group_id).await[0]["name"],
        "Renamed in SQL"
    );
    // Archived statuses are always read from the database.
    admin
        .get(&format!("{}?archived=true", statuses_of(&group_id)))
        .await
        .assert_status(200);
}

#[sqlx::test]
async fn lists_still_work_while_the_cache_is_down(db: PgPool) {
    let app = TestApp::new(db);
    let store = app.cache_store.clone().unwrap();
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let workspace = workspaces::create(&admin, "Engineering").await;
    let group_id = common::groups::create(&admin, &workspace, "Backend").await;

    store.set_unavailable(true);
    assert_eq!(
        names(&admin.get(&tags_of(&workspace)).await.body["items"]).len(),
        3
    );
    admin
        .post(&tags_of(&workspace), json!({ "name": "Offline" }))
        .await
        .assert_status(201);
    assert_eq!(
        names(&admin.get(&tags_of(&workspace)).await.body["items"]).len(),
        4
    );
    assert_eq!(statuses::list(&admin, &group_id).await.len(), 4);
}

#[sqlx::test]
async fn field_lists_are_cached_until_a_field_changes(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let board = Board::new(&admin).await;
    let points = create(&admin, &board.group, "Points", "number", &[]).await;
    admin.get(&fields_of(&board.group)).await.assert_status(200);

    // Changed behind the API's back: the cached list does not see it yet.
    sqlx::query("UPDATE tasks.custom_fields SET name = 'Renamed in SQL' WHERE id = $1")
        .bind(uuid::Uuid::parse_str(points["id"].as_str().unwrap()).unwrap())
        .execute(&app.db)
        .await
        .unwrap();
    assert_eq!(
        field_names(&admin.get(&fields_of(&board.group)).await.body),
        ["Points"]
    );

    // Any change through the API drops the entry.
    create(&admin, &board.group, "Due", "date", &[]).await;
    let fresh = admin.get(&fields_of(&board.group)).await;
    assert_eq!(field_names(&fresh.body), ["Renamed in SQL", "Due"]);

    // Other groups' members never see the list (access is checked in Postgres).
    let (_, outsider) = app.logged_in("pm@example.com", Role::ProjectManager).await;
    outsider
        .get(&fields_of(&board.group))
        .await
        .assert_status(404);
}
