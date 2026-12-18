//! Due-date triggers are scanned per workspace local day, with one activity
//! per task/day/offset even if the daily job runs twice.

#![allow(
    clippy::unwrap_used,
    reason = "a panic in an assertion helper is a test failure"
)]

mod common;

use common::{
    TestApp, automations as api,
    tasks::{self, Board},
    tracking,
};
use lava_up::{
    jobs::{self, AutomationDueDateJob, Job},
    users::model::Role,
};
use serde_json::{Value, json};
use sqlx::PgPool;

fn comment() -> Value {
    json!({ "kind": "post_comment", "body": "Due soon" })
}

async fn enqueue_scan(db: &PgPool, workspace: &str, day: &str) {
    let job = Job::AutomationDueDate(AutomationDueDateJob {
        workspace_id: workspace.parse().unwrap(),
        day: day.to_owned(),
    });
    jobs::enqueue(db, &job, &format!("scan:{workspace}:{day}"), None)
        .await
        .unwrap();
}

#[sqlx::test]
async fn local_scans_fire_before_and_after_the_due_date(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let board = Board::new(&admin).await;
    admin
        .put(
            &tracking::time_zone(&board.workspace),
            json!({ "time_zone": "Pacific/Auckland" }),
        )
        .await
        .assert_status(200);

    let before = api::create(
        &admin,
        &board.group,
        json!({
            "name": "Before",
            "trigger": { "kind": "due_date_reached", "offset_days": -1 },
            "actions": [comment()]
        }),
    )
    .await;
    let after = api::create(
        &admin,
        &board.group,
        json!({
            "name": "After",
            "trigger": { "kind": "due_date_reached", "offset_days": 1 },
            "actions": [comment()]
        }),
    )
    .await;
    let upcoming = tasks::create_with(
        &admin,
        &board.group,
        json!({ "title": "Upcoming", "due_date": "2026-11-28" }),
    )
    .await["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let overdue = tasks::create_with(
        &admin,
        &board.group,
        json!({ "title": "Overdue", "due_date": "2026-11-26" }),
    )
    .await["id"]
        .as_str()
        .unwrap()
        .to_owned();

    // Running twice must not duplicate the activity or the run.
    for _ in 0..2 {
        enqueue_scan(&app.db, &board.workspace, "2026-11-27").await;
    }
    common::live::run_jobs(&app).await;

    assert_eq!(
        api::outcomes(&app.db, &before).await,
        [("succeeded".into(), None)]
    );
    assert_eq!(
        api::outcomes(&app.db, &after).await,
        [("succeeded".into(), None)]
    );
    let runs = sqlx::query!(
        r#"SELECT task_id, source_activity_id FROM automations.automation_runs
           WHERE automation_id = $1"#,
        uuid::Uuid::parse_str(&before).unwrap(),
    )
    .fetch_all(&app.db)
    .await
    .unwrap();
    assert_eq!(runs.len(), 1);
    assert_eq!(runs[0].task_id, uuid::Uuid::parse_str(&upcoming).unwrap());
    let details: Value =
        sqlx::query_scalar("SELECT details FROM tasks.task_activity WHERE id = $1")
            .bind(runs[0].source_activity_id.unwrap())
            .fetch_one(&app.db)
            .await
            .unwrap();
    assert_eq!(details, json!({ "day": "2026-11-27", "offset_days": -1 }));
    assert_eq!(
        &api::activity_depths(&app.db, &upcoming).await[..2],
        &[0, 0]
    );
    assert_eq!(&api::activity_depths(&app.db, &overdue).await[..2], &[0, 0]);
}

#[sqlx::test]
async fn seeding_schedules_one_local_scan_per_workspace(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let _first = Board::new(&admin).await;
    let _second = Board::new(&admin).await;
    app.state.automations.seed_due_date_jobs().await.unwrap();
    app.state.automations.seed_due_date_jobs().await.unwrap();
    let count: i64 = sqlx::query_scalar!(
        r#"SELECT count(*) AS "count!" FROM ops.jobs WHERE kind = 'automation_due_date'"#
    )
    .fetch_one(&app.db)
    .await
    .unwrap();
    assert_eq!(count, 2);
}
