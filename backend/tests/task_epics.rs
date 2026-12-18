//! Putting tasks into epics, and epic progress.

mod common;

use common::{
    TestApp,
    epics::{create, epic, progress, set, task_epic},
    statuses::{self, id_of},
    tasks::{Board, create as create_task, create_with, task},
};
use lava_up::users::model::Role;
use serde_json::json;
use sqlx::PgPool;

#[sqlx::test]
async fn subtasks_follow_their_parents_epic(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let board = Board::new(&admin).await;
    let accounts = create(&admin, &board.group, "Accounts").await;
    let parent = create_task(&admin, &board.group, "Parent").await;
    let child = create_with(
        &admin,
        &board.group,
        json!({ "title": "Child", "parent_task_id": parent }),
    )
    .await;
    let child = child["id"].as_str().unwrap();

    assert_eq!(
        set(&admin, &parent, Some(&accounts)).await["epic_id"],
        accounts.as_str()
    );
    assert_eq!(
        admin.get(&task(child)).await.body["epic_id"],
        accounts.as_str()
    );
    let response = admin
        .put(&task_epic(child), json!({ "epic_id": null }))
        .await;
    response.assert_status(422);
    assert!(response.body["error"]["fields"]["epic_id"].is_string());

    assert!(set(&admin, &parent, None).await["epic_id"].is_null());
    assert!(admin.get(&task(child)).await.body["epic_id"].is_null());
    let history: Vec<serde_json::Value> = sqlx::query_scalar!(
        "SELECT details FROM tasks.task_activity WHERE kind = 'epic_changed' ORDER BY id"
    )
    .fetch_all(&app.db)
    .await
    .unwrap();
    assert_eq!(history.len(), 4);
    assert_eq!(history[0], json!({ "from": null, "to": accounts }));
}

#[sqlx::test]
async fn only_open_epics_of_the_group_take_tasks(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let (developer_id, developer) = app.logged_in("dev@example.com", Role::Developer).await;
    let board = Board::new(&admin).await;
    board.join(&admin, developer_id).await;
    let other_board = Board::new(&admin).await;
    let theirs = create(&admin, &other_board.group, "Theirs").await;
    let archived = create(&admin, &board.group, "Old").await;
    admin
        .post(&format!("{}/archive", epic(&archived)), json!({}))
        .await
        .assert_status(200);
    let open = create_task(&admin, &board.group, "Open").await;

    let path = task_epic(&open);
    admin
        .put(&path, json!({ "epic_id": theirs }))
        .await
        .assert_status(422);
    admin
        .put(&path, json!({ "epic_id": archived }))
        .await
        .assert_status(409);
    admin.put(&path, json!({})).await.assert_status(422);
    developer
        .put(&path, json!({ "epic_id": null }))
        .await
        .assert_status(403);
}

#[sqlx::test]
async fn epic_progress_counts_status_categories_of_its_tasks(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let board = Board::new(&admin).await;
    let workflow = statuses::list(&admin, &board.group).await;
    let done = id_of(&workflow, "Done").to_owned();
    let in_progress = id_of(&workflow, "In Progress").to_owned();
    let dropped = statuses::create(&admin, &board.group, "Dropped", "cancelled").await;
    let accounts = create(&admin, &board.group, "Accounts").await;

    let parent = create_with(
        &admin,
        &board.group,
        json!({ "title": "Login", "status_id": done }),
    )
    .await;
    let parent = parent["id"].as_str().unwrap();
    for status in [&done, &in_progress] {
        let body = json!({ "title": "Sub", "parent_task_id": parent, "status_id": status });
        create_with(&admin, &board.group, body).await;
    }
    let cancelled = create_with(
        &admin,
        &board.group,
        json!({ "title": "No", "status_id": dropped["id"] }),
    )
    .await;
    let cancelled = cancelled["id"].as_str().unwrap();
    let archived = create_task(&admin, &board.group, "Archived").await;
    for root in [parent, cancelled, archived.as_str()] {
        set(&admin, root, Some(&accounts)).await;
    }
    admin
        .post(&format!("{}/archive", task(&archived)), json!({}))
        .await
        .assert_status(200);

    // Two done and one in progress (subtasks count); cancelled is left out
    // of the percentage, archived tasks out of everything.
    let tasks =
        json!({ "not_started": 0, "active": 1, "completed": 2, "cancelled": 1, "percent": 66 });
    let points =
        json!({ "not_started": 0, "active": 0, "completed": 0, "cancelled": 0, "percent": null });
    let expected = json!({ "tasks": tasks, "points": points });
    assert_eq!(progress(&admin, &accounts).await, expected);
}
