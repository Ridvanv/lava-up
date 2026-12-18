//! Time estimates and summaries: roll-up over subtasks, days, weeks and the
//! workspace time zone.

mod common;

use common::{
    TestApp,
    tasks::{Board, create, create_with, id as task_id_of},
    tracking::{estimate, log, summary, time_zone},
};
use lava_up::users::model::Role;
use serde_json::{Value, json};
use sqlx::PgPool;

/// A board with a parent task, a subtask, and two members who log time on them.
struct Setup {
    board: Board,
    parent: String,
    subtask: String,
    developer_id: String,
    colleague_id: String,
}

async fn setup(app: &TestApp, admin: &common::Client) -> (Setup, common::Client, common::Client) {
    let (developer_uuid, developer) = app.logged_in("dev@example.com", Role::Developer).await;
    let (colleague_uuid, colleague) = app.logged_in("ana@example.com", Role::Developer).await;
    let board = Board::new(admin).await;
    board.join(admin, developer_uuid).await;
    board.join(admin, colleague_uuid).await;
    let parent = create(admin, &board.group, "Checkout").await;
    let subtask = task_id_of(
        &create_with(
            admin,
            &board.group,
            json!({ "title": "Payment form", "parent_task_id": parent }),
        )
        .await,
    );
    let setup = Setup {
        board,
        parent,
        subtask,
        developer_id: developer_uuid.to_string(),
        colleague_id: colleague_uuid.to_string(),
    };
    (setup, developer, colleague)
}

fn seconds_of(list: &Value, user_id: &str) -> i64 {
    list["users"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|user| user["user_id"] == user_id)
        .and_then(|user| user["seconds"].as_i64())
        .unwrap_or(0)
}

#[sqlx::test]
async fn estimates_and_totals_roll_up_over_subtasks(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let (setup, developer, colleague) = setup(&app, &admin).await;

    admin
        .put(&estimate(&setup.parent), json!({ "minutes": 120 }))
        .await
        .assert_status(200);
    // Developers who are not assigned may not estimate someone else's task.
    developer
        .put(&estimate(&setup.subtask), json!({ "minutes": 30 }))
        .await
        .assert_status(403);
    admin
        .put(&estimate(&setup.subtask), json!({ "minutes": 30 }))
        .await
        .assert_status(200);

    log(&developer, &setup.parent, "2026-11-04T09:00:00Z", 3600).await;
    log(&colleague, &setup.subtask, "2026-11-04T10:00:00Z", 1800).await;
    log(&developer, &setup.subtask, "2026-11-04T11:00:00Z", 60).await;

    // The parent counts its subtasks: time, and both estimates.
    let parent = developer.get(&summary(&setup.parent)).await;
    parent.assert_status(200);
    assert_eq!(parent.body["estimate_minutes"], 120);
    assert_eq!(parent.body["total_estimate_minutes"], 150);
    assert_eq!(parent.body["spent_seconds"], 5460);
    assert_eq!(seconds_of(&parent.body, &setup.developer_id), 3660);
    assert_eq!(seconds_of(&parent.body, &setup.colleague_id), 1800);
    assert_eq!(
        parent.body["days"],
        json!([{ "start": "2026-11-04", "seconds": 5460 }])
    );
    // 2026-11-04 is a Wednesday; its week starts on Monday.
    assert_eq!(
        parent.body["weeks"],
        json!([{ "start": "2026-11-02", "seconds": 5460 }])
    );

    // A subtask only counts itself.
    let subtask = colleague.get(&summary(&setup.subtask)).await;
    assert_eq!(subtask.body["estimate_minutes"], 30);
    assert_eq!(subtask.body["total_estimate_minutes"], 30);
    assert_eq!(subtask.body["spent_seconds"], 1860);

    // Clearing the estimate and a negative one.
    admin
        .put(&estimate(&setup.subtask), json!({ "minutes": null }))
        .await
        .assert_status(200);
    let cleared = admin.get(&summary(&setup.subtask)).await;
    assert!(cleared.body["estimate_minutes"].is_null());
    admin
        .put(&estimate(&setup.subtask), json!({ "minutes": -5 }))
        .await
        .assert_status(422);
}

#[sqlx::test]
async fn the_workspace_time_zone_decides_which_day_an_entry_falls_on(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let (setup, developer, colleague) = setup(&app, &admin).await;
    log(&developer, &setup.parent, "2026-11-04T09:00:00Z", 3600).await;
    log(&colleague, &setup.subtask, "2026-11-04T11:30:00Z", 1800).await;

    // In UTC both entries fall on 4 November.
    let utc = developer.get(&summary(&setup.parent)).await;
    assert_eq!(
        utc.body["days"],
        json!([{ "start": "2026-11-04", "seconds": 5400 }])
    );

    // In Auckland (UTC+13 in November) the second one is already the 5th.
    admin
        .put(
            &time_zone(&setup.board.workspace),
            json!({ "time_zone": "Pacific/Auckland" }),
        )
        .await
        .assert_status(200);
    let auckland = developer.get(&summary(&setup.parent)).await;
    assert_eq!(
        auckland.body["days"],
        json!([
            { "start": "2026-11-04", "seconds": 3600 },
            { "start": "2026-11-05", "seconds": 1800 }
        ])
    );
    assert_eq!(
        auckland.body["weeks"],
        json!([{ "start": "2026-11-02", "seconds": 5400 }])
    );
}
