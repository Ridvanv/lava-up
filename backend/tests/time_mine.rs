//! "My time": the caller's entries and totals across the workspaces they can see.

mod common;

use common::{
    TestApp,
    tasks::{Board, create},
    tracking::{MY_ENTRIES, MY_TOTALS, log, start},
};
use lava_up::users::model::Role;
use serde_json::json;
use sqlx::PgPool;

const RANGE: &str = "from=2026-11-01&to=2026-11-30";

#[sqlx::test]
async fn my_time_spans_workspaces_and_only_shows_the_callers_entries(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let (developer_id, developer) = app.logged_in("dev@example.com", Role::Developer).await;
    let (_, outsider) = app.logged_in("outsider@example.com", Role::Developer).await;

    let first_board = Board::new(&admin).await;
    first_board.join(&admin, developer_id).await;
    let first_task = create(&admin, &first_board.group, "Login").await;
    let second_board = Board::new(&admin).await;
    second_board.join(&admin, developer_id).await;
    let second_task = create(&admin, &second_board.group, "Invoices").await;

    log(&developer, &first_task, "2026-11-04T09:00:00Z", 600).await;
    log(&developer, &second_task, "2026-11-05T09:00:00Z", 900).await;
    log(&developer, &second_task, "2026-11-05T12:00:00Z", 30).await;

    // Entries are listed oldest first and page with a cursor.
    let page = developer
        .get(&format!("{MY_ENTRIES}?{RANGE}&limit=2"))
        .await;
    page.assert_status(200);
    assert_eq!(page.body["items"].as_array().unwrap().len(), 2);
    let cursor = page.body["next_cursor"].as_str().unwrap().to_owned();
    let rest = developer
        .get(&format!("{MY_ENTRIES}?{RANGE}&limit=2&cursor={cursor}"))
        .await;
    assert_eq!(rest.body["items"].as_array().unwrap().len(), 1);
    assert!(rest.body["next_cursor"].is_null());

    // The admin sees every task but only their own entries: none here.
    let admin_list = admin.get(&format!("{MY_ENTRIES}?{RANGE}")).await;
    assert!(admin_list.body["items"].as_array().unwrap().is_empty());
    let outsider_totals = outsider.get(&format!("{MY_TOTALS}?{RANGE}")).await;
    assert!(outsider_totals.body["tasks"].as_array().unwrap().is_empty());

    // Totals per day, per week and per task (2026-11-04 and 05 are one week).
    let totals = developer.get(&format!("{MY_TOTALS}?{RANGE}")).await;
    totals.assert_status(200);
    assert_eq!(
        totals.body["days"],
        json!([
            { "start": "2026-11-04", "seconds": 600 },
            { "start": "2026-11-05", "seconds": 930 }
        ])
    );
    assert_eq!(
        totals.body["weeks"],
        json!([{ "start": "2026-11-02", "seconds": 1530 }])
    );
    let per_task = totals.body["tasks"].as_array().unwrap();
    assert_eq!(per_task.len(), 2);
    assert!(per_task.iter().any(|task| task["seconds"] == 600));
    assert!(per_task.iter().any(|task| task["seconds"] == 930));

    // A running timer is not counted until it stops.
    start(&developer, &first_task).await;
    let during = developer.get(&format!("{MY_TOTALS}?{RANGE}")).await;
    assert_eq!(during.body["weeks"], totals.body["weeks"]);
}

#[sqlx::test]
async fn my_time_rejects_bad_date_ranges(db: PgPool) {
    let app = TestApp::new(db);
    let (_, developer) = app.logged_in("dev@example.com", Role::Developer).await;

    let backwards = developer
        .get(&format!("{MY_TOTALS}?from=2026-11-30&to=2026-11-01"))
        .await;
    backwards.assert_status(422);
    let impossible = developer
        .get(&format!("{MY_TOTALS}?from=2026-02-30&to=2026-03-01"))
        .await;
    impossible.assert_status(422);
    let too_long = developer
        .get(&format!("{MY_ENTRIES}?from=2025-01-01&to=2026-12-31"))
        .await;
    too_long.assert_status(422);
    let missing = developer
        .get(&format!("{MY_ENTRIES}?from=2026-11-01"))
        .await;
    assert_eq!(missing.status, 400);
}
