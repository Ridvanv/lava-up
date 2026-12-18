//! Creating and editing tasks, task keys, and statuses of tasks.

mod common;

use common::{
    TestApp, statuses,
    tasks::{Board, by_key, create, create_with, id, task, tasks_of},
};
use lava_up::users::model::Role;
use serde_json::json;
use sqlx::PgPool;

#[sqlx::test]
async fn new_tasks_get_the_next_key_and_the_default_status(db: PgPool) {
    let app = TestApp::new(db);
    let (admin_id, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let board = Board::new(&admin).await;

    let first = create_with(
        &admin,
        &board.group,
        json!({ "title": "  Fix login ", "description": "# Steps\n\n1. Open", "priority": "high",
                "start_date": "2026-11-19", "due_date": "2026-11-30" }),
    )
    .await;
    assert_eq!(first["key"], "WEB-1");
    assert_eq!(first["number"], 1);
    assert_eq!(first["title"], "Fix login");
    assert_eq!(first["status"]["name"], "To Do");
    assert_eq!(first["status"]["category"], "not_started");
    assert_eq!(first["priority"], "high");
    assert_eq!(first["start_date"], "2026-11-19");
    assert_eq!(first["due_date"], "2026-11-30");
    assert_eq!(first["workspace_id"], board.workspace.as_str());
    assert_eq!(first["created_by"], admin_id.to_string());
    assert!(first["parent_task_id"].is_null());
    assert_eq!(first["assignees"], json!([]));
    assert_eq!(first["subtask_count"], 0);

    // Numbers increase and are never reused, even after a delete.
    let second = create(&admin, &board.group, "Second").await;
    admin.delete(&task(&second)).await.assert_status(204);
    admin.get(&task(&second)).await.assert_status(404);
    let third = create_with(&admin, &board.group, json!({})).await;
    assert_eq!(third["key"], "WEB-3");

    // Keys are found in any case, within their workspace only.
    let found = admin.get(&by_key(&board.workspace, "web-1")).await;
    found.assert_status(200);
    assert_eq!(found.body["id"], first["id"]);
    for missing in ["WEB-2", "WEB-0", "nonsense", "OPS-1"] {
        admin
            .get(&by_key(&board.workspace, missing))
            .await
            .assert_status(404);
    }
    let other = Board::new(&admin).await;
    admin
        .get(&by_key(&other.workspace, "WEB-1"))
        .await
        .assert_status(404);
}

#[sqlx::test]
async fn invalid_input_is_rejected_with_field_errors(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let board = Board::new(&admin).await;

    let invalid = admin
        .post(
            &tasks_of(&board.group),
            json!({ "title": " ", "description": "x".repeat(20_001), "start_date": "2026-02-30",
                    "due_date": "tomorrow" }),
        )
        .await;
    invalid.assert_status(422);
    let fields = &invalid.body["error"]["fields"];
    for field in ["title", "description", "start_date", "due_date"] {
        assert!(fields[field].is_string(), "{field}: {fields}");
    }
    let reversed = admin
        .post(
            &tasks_of(&board.group),
            json!({ "title": "Dates", "start_date": "2026-12-02", "due_date": "2026-12-01" }),
        )
        .await;
    reversed.assert_status(422);
    assert!(reversed.body["error"]["fields"]["due_date"].is_string());
    admin
        .post(
            &tasks_of(&board.group),
            json!({ "title": "Odd", "priority": "someday" }),
        )
        .await
        .assert_status(400);
    admin
        .post(
            &tasks_of(&uuid::Uuid::now_v7().to_string()),
            json!({ "title": "Nowhere" }),
        )
        .await
        .assert_status(404);
}

#[sqlx::test]
async fn editing_changes_only_the_given_fields(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let board = Board::new(&admin).await;
    let created = create_with(
        &admin,
        &board.group,
        json!({ "title": "Draft", "description": "Notes", "priority": "low",
                "due_date": "2026-12-01" }),
    )
    .await;
    let path = task(&id(&created));

    let edited = admin
        .patch(
            &path,
            json!({ "title": "Final", "description": null, "priority": null,
                    "start_date": "2026-11-20" }),
        )
        .await;
    edited.assert_status(200);
    assert_eq!(edited.body["title"], "Final");
    assert!(edited.body["description"].is_null());
    assert!(edited.body["priority"].is_null());
    assert_eq!(edited.body["start_date"], "2026-11-20");
    assert_eq!(edited.body["due_date"], "2026-12-01");
    assert_eq!(edited.body["key"], created["key"]);

    // The merged dates must stay in order.
    let reversed = admin
        .patch(&path, json!({ "due_date": "2026-11-01" }))
        .await;
    reversed.assert_status(422);
    assert!(reversed.body["error"]["fields"]["due_date"].is_string());
    admin
        .patch(&path, json!({ "key": "WEB-9" }))
        .await
        .assert_status(400);
}

#[sqlx::test]
async fn tasks_move_between_active_statuses_of_their_own_group(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let board = Board::new(&admin).await;
    let other = Board::new(&admin).await;
    let workflow = statuses::list(&admin, &board.group).await;
    let in_progress = statuses::id_of(&workflow, "In Progress");
    let review = statuses::id_of(&workflow, "In Review");
    let foreign = statuses::list(&admin, &other.group).await;
    let path = task(&create(&admin, &board.group, "Move me").await);

    let moved = admin
        .patch(&path, json!({ "status_id": in_progress }))
        .await;
    moved.assert_status(200);
    assert_eq!(moved.body["status"]["name"], "In Progress");
    assert_eq!(moved.body["status"]["category"], "active");

    let wrong_group = admin
        .patch(
            &path,
            json!({ "status_id": statuses::id_of(&foreign, "Done") }),
        )
        .await;
    wrong_group.assert_status(422);
    assert!(wrong_group.body["error"]["fields"]["status_id"].is_string());

    admin
        .post(&format!("{}/archive", statuses::status(review)), json!({}))
        .await
        .assert_status(200);
    admin
        .patch(&path, json!({ "status_id": review }))
        .await
        .assert_status(422);
    create_with(&admin, &board.group, json!({ "status_id": in_progress })).await;

    // A status that tasks use cannot be deleted; an unused one can.
    let used = admin.delete(&statuses::status(in_progress)).await;
    used.assert_status(409);
    assert_eq!(used.error_code(), "conflict");
    admin
        .delete(&statuses::status(review))
        .await
        .assert_status(204);
}
