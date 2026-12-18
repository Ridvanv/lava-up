//! "Once per task": a rule runs a single time on each task.

use super::{
    PgPool, Role, TestApp, api, assert_outcomes, common, json,
    tasks::{self, Board},
};

#[sqlx::test]
async fn once_per_task_runs_a_single_time_per_task(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let board = Board::new(&admin).await;
    let first = tasks::create(&admin, &board.group, "First").await;
    let second = tasks::create(&admin, &board.group, "Second").await;
    let once = api::create(
        &admin,
        &board.group,
        json!({
            "name": "Once",
            "trigger": { "kind": "priority_changed" },
            "conditions": [{ "kind": "once_per_task" }],
            "actions": [super::comment()]
        }),
    )
    .await;

    for priority in ["high", "low"] {
        admin
            .patch(&tasks::task(&first), json!({ "priority": priority }))
            .await
            .assert_status(200);
        common::live::run_jobs(&app).await;
    }
    admin
        .patch(&tasks::task(&second), json!({ "priority": "urgent" }))
        .await
        .assert_status(200);
    common::live::run_jobs(&app).await;

    // Runs are listed oldest first: First ran, First again was skipped, Second ran.
    assert_outcomes(&app, &once, &["succeeded", "skipped", "succeeded"]).await;
}
