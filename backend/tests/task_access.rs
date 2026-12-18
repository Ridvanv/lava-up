//! Who may read, create, edit, archive and delete tasks.

mod common;

use common::{
    TestApp,
    tasks::{Board, assignee, create, task, task_tag, tasks_of},
};
use lava_up::users::model::Role;
use serde_json::json;
use sqlx::PgPool;

#[sqlx::test]
async fn developers_edit_only_the_tasks_assigned_to_them(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let (developer_id, developer) = app.logged_in("dev@example.com", Role::Developer).await;
    let board = Board::new(&admin).await;
    board.join(&admin, developer_id).await;
    let mine = create(&admin, &board.group, "Mine").await;
    let theirs = create(&admin, &board.group, "Theirs").await;
    admin
        .put(&assignee(&mine, developer_id), json!({}))
        .await
        .assert_status(200);
    let bug = common::tags::create(&admin, &board.workspace, "Bug").await;

    // Reading is fine; changing someone else's task is not.
    developer.get(&task(&theirs)).await.assert_status(200);
    developer
        .patch(&task(&theirs), json!({ "title": "Mine now" }))
        .await
        .assert_status(403);
    developer
        .put(&task_tag(&theirs, &bug), json!({}))
        .await
        .assert_status(403);

    // Their own task: fields, status and tags, but not the parent.
    let edited = developer
        .patch(
            &task(&mine),
            json!({ "title": "Done soon", "priority": "urgent" }),
        )
        .await;
    edited.assert_status(200);
    assert_eq!(edited.body["priority"], "urgent");
    developer
        .put(&task_tag(&mine, &bug), json!({}))
        .await
        .assert_status(200);
    developer
        .patch(&task(&mine), json!({ "parent_task_id": theirs }))
        .await
        .assert_status(403);

    // Creating, assigning, ordering, archiving and deleting need more.
    let attempts = [
        developer
            .post(&tasks_of(&board.group), json!({ "title": "New" }))
            .await,
        developer
            .put(&assignee(&theirs, developer_id), json!({}))
            .await,
        developer
            .put(&format!("{}/position", task(&mine)), json!({}))
            .await,
        developer
            .post(&format!("{}/archive", task(&mine)), json!({}))
            .await,
        developer.delete(&task(&mine)).await,
    ];
    for attempt in attempts {
        attempt.assert_status(403);
    }
}

#[sqlx::test]
async fn product_owners_manage_tasks_and_project_managers_delete_them(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let (owner_id, owner) = app.logged_in("po@example.com", Role::ProductOwner).await;
    let (manager_id, manager) = app.logged_in("pm@example.com", Role::ProjectManager).await;
    let board = Board::new(&admin).await;
    board.join(&admin, owner_id).await;
    board.join(&admin, manager_id).await;

    let created = owner
        .post(&tasks_of(&board.group), json!({ "title": "Plan" }))
        .await;
    created.assert_status(201);
    let id = created.body["id"].as_str().unwrap().to_owned();
    owner
        .patch(&task(&id), json!({ "title": "Plan v2" }))
        .await
        .assert_status(200);
    owner
        .post(&format!("{}/archive", task(&id)), json!({}))
        .await
        .assert_status(200);
    owner.delete(&task(&id)).await.assert_status(403);
    manager.delete(&task(&id)).await.assert_status(204);
}

#[sqlx::test]
async fn tasks_of_groups_the_caller_cannot_see_do_not_exist(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let (outsider_id, outsider) = app.logged_in("pm@example.com", Role::ProjectManager).await;
    let board = Board::new(&admin).await;
    // A workspace member who is not in the group.
    common::groups::join_workspace(&admin, &board.workspace, outsider_id).await;
    let id = create(&admin, &board.group, "Secret").await;

    outsider.get(&task(&id)).await.assert_status(404);
    outsider
        .get(&tasks_of(&board.group))
        .await
        .assert_status(404);
    outsider
        .get(&common::tasks::by_key(&board.workspace, "WEB-1"))
        .await
        .assert_status(404);
    outsider
        .patch(&task(&id), json!({ "title": "Mine" }))
        .await
        .assert_status(404);
    outsider
        .post(&tasks_of(&board.group), json!({ "title": "Sneaky" }))
        .await
        .assert_status(404);
}

#[sqlx::test]
async fn tasks_of_archived_groups_are_read_only(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let board = Board::new(&admin).await;
    let id = create(&admin, &board.group, "Frozen").await;
    admin
        .post(
            &format!("/api/v1/groups/{}/archive", board.group),
            json!({}),
        )
        .await
        .assert_status(200);

    admin.get(&task(&id)).await.assert_status(200);
    let attempts = [
        admin.patch(&task(&id), json!({ "title": "Thawed" })).await,
        admin
            .post(&tasks_of(&board.group), json!({ "title": "New" }))
            .await,
        admin
            .post(&format!("{}/archive", task(&id)), json!({}))
            .await,
        admin.delete(&task(&id)).await,
    ];
    for attempt in attempts {
        attempt.assert_status(409);
    }
}
