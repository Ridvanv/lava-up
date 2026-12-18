//! Time entries: timers, manual entries, who may change them, and archiving.

mod common;

use common::{
    TestApp,
    tasks::{Board, create, task},
    tracking::{entry, entry_of, id, log, start, stop, task_entries, timer},
};
use lava_up::users::model::Role;
use serde_json::json;
use sqlx::PgPool;

#[sqlx::test]
async fn members_time_tasks_with_timers_and_manual_entries(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let (developer_id, developer) = app.logged_in("dev@example.com", Role::Developer).await;
    let board = Board::new(&admin).await;
    board.join(&admin, developer_id).await;
    let first = create(&admin, &board.group, "Login").await;
    let second = create(&admin, &board.group, "Logout").await;

    // A timer starts running; the entry has no end yet.
    let running = start(&developer, &first).await;
    assert!(running["ended_at"].is_null());
    assert!(running["duration_seconds"].is_null());
    assert_eq!(running["user_id"], developer_id.to_string());
    assert!(running["task_key"].as_str().unwrap().starts_with("WEB-"));

    // Starting another timer, on another task, stops the first one.
    let next = start(&developer, &second).await;
    let listed = developer.get(&task_entries(&first)).await;
    let stopped_first = entry_of(&listed.body, &developer_id.to_string()).unwrap();
    assert!(stopped_first["ended_at"].is_string());
    assert!(stopped_first["duration_seconds"].as_i64().unwrap() >= 0);

    // Stopping the running timer ends it; stopping it again is a conflict.
    let ended = developer.post(&stop(&id(&next)), json!({})).await;
    ended.assert_status(200);
    assert!(ended.body["ended_at"].is_string());
    developer
        .post(&stop(&id(&next)), json!({}))
        .await
        .assert_status(409);

    // A manual entry, logged after the fact, with an explicit duration.
    let manual = log(&developer, &first, "2026-11-02T09:00:00Z", 5400).await;
    assert_eq!(manual["started_at"], "2026-11-02T09:00:00Z");
    assert_eq!(manual["ended_at"], "2026-11-02T10:30:00Z");
    assert_eq!(manual["duration_seconds"], 5400);
    assert_eq!(manual["note"], serde_json::Value::Null);

    // Negative tests: durations and notes are checked.
    developer
        .post(
            &task_entries(&first),
            json!({ "started_at": "2026-11-02T09:00:00Z", "duration_seconds": 0 }),
        )
        .await
        .assert_status(422);
    developer
        .post(
            &task_entries(&first),
            json!({ "started_at": "2026-11-02T09:00:00Z", "duration_seconds": 60, "unknown": 1 }),
        )
        .await
        .assert_status(400);
}

#[sqlx::test]
async fn only_visible_tasks_take_time_and_only_owners_change_it(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let (developer_id, developer) = app.logged_in("dev@example.com", Role::Developer).await;
    let (colleague_id, colleague) = app.logged_in("ana@example.com", Role::Developer).await;
    let (_, outsider) = app.logged_in("outsider@example.com", Role::Developer).await;
    let board = Board::new(&admin).await;
    board.join(&admin, developer_id).await;
    board.join(&admin, colleague_id).await;
    let id_of_task = create(&admin, &board.group, "Login").await;
    let logged = log(&developer, &id_of_task, "2026-11-02T09:00:00Z", 600).await;

    // Outsiders learn nothing about the task: it looks absent.
    outsider
        .post(&timer(&id_of_task), json!({}))
        .await
        .assert_status(404);
    outsider
        .get(&task_entries(&id_of_task))
        .await
        .assert_status(404);
    outsider
        .patch(&entry(&id(&logged)), json!({ "note": "mine" }))
        .await
        .assert_status(404);

    // Members see each other's entries, but only the owner (or a manager) changes them.
    let listed = colleague.get(&task_entries(&id_of_task)).await;
    assert_eq!(listed.body["items"].as_array().unwrap().len(), 1);
    colleague
        .patch(&entry(&id(&logged)), json!({ "note": "mine" }))
        .await
        .assert_status(403);
    colleague
        .delete(&entry(&id(&logged)))
        .await
        .assert_status(403);

    let by_admin = admin
        .patch(&entry(&id(&logged)), json!({ "note": "  Reviewed  " }))
        .await;
    by_admin.assert_status(200);
    assert_eq!(by_admin.body["note"], "Reviewed");

    // Clearing the note with a blank one; a changed end must follow the start.
    let blank = developer
        .patch(&entry(&id(&logged)), json!({ "note": "   " }))
        .await;
    blank.assert_status(200);
    assert!(blank.body["note"].is_null());
    let backwards = developer
        .patch(
            &entry(&id(&logged)),
            json!({ "ended_at": "2026-11-02T08:00:00Z" }),
        )
        .await;
    backwards.assert_status(422);
    assert_eq!(backwards.error_code(), "validation_error");

    // The owner deletes their entry for good.
    developer
        .delete(&entry(&id(&logged)))
        .await
        .assert_status(204);
    let after = developer.get(&task_entries(&id_of_task)).await;
    assert!(after.body["items"].as_array().unwrap().is_empty());
}

#[sqlx::test]
async fn archived_tasks_take_no_time_but_a_running_timer_can_stop(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let (developer_id, developer) = app.logged_in("dev@example.com", Role::Developer).await;
    let board = Board::new(&admin).await;
    board.join(&admin, developer_id).await;
    let archived = create(&admin, &board.group, "Old").await;
    let kept = create(&admin, &board.group, "New").await;
    let running = start(&developer, &archived).await;
    let logged = log(&developer, &archived, "2026-11-02T09:00:00Z", 60).await;

    admin
        .post(&format!("{}/archive", task(&archived)), json!({}))
        .await
        .assert_status(200);

    // No new time and no edits on an archived task.
    developer
        .post(&timer(&archived), json!({}))
        .await
        .assert_status(409);
    developer
        .post(
            &task_entries(&archived),
            json!({ "started_at": "2026-11-02T09:00:00Z", "duration_seconds": 60 }),
        )
        .await
        .assert_status(409);
    developer
        .patch(&entry(&id(&logged)), json!({ "note": "late" }))
        .await
        .assert_status(409);

    // A running timer on it still ends, so it cannot run for good.
    let ended = developer.post(&stop(&id(&running)), json!({})).await;
    ended.assert_status(200);
    assert!(ended.body["ended_at"].is_string());

    // Time can be logged on a live task again.
    log(&developer, &kept, "2026-11-02T09:00:00Z", 60).await;
}
