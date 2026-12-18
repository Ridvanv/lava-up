//! Helpers for recurring task tests.

use serde_json::{Value, json};
use time::{Duration, OffsetDateTime};

use super::{Client, TestApp, statuses, tasks};

pub fn recurrence_of(task_id: &str) -> String {
    format!("/api/v1/tasks/{task_id}/recurrence")
}

/// Runs every due background job, as the worker does at startup.
pub async fn run_jobs(app: &TestApp) {
    lava_up::jobs::run_pending(&app.db, &app.state.recurrence)
        .await
        .unwrap();
}

/// Makes every queued job due now, so `run_jobs` picks it up.
pub async fn make_jobs_due(app: &TestApp) {
    sqlx::query!("UPDATE ops.jobs SET run_at = clock_timestamp() WHERE status = 'queued'")
        .execute(&app.db)
        .await
        .unwrap();
}

/// The `YYYY-MM-DD` date `days` from today, in UTC (the default zone).
pub fn day_from_today(days: i64) -> String {
    let date = (OffsetDateTime::now_utc() + Duration::days(days)).date();
    date.to_string()
}

/// The id of the group's status in the Completed category.
pub async fn completed_status(client: &Client, group_id: &str) -> String {
    let list = statuses::list(client, group_id).await;
    list.iter()
        .find(|status| status["category"] == "completed")
        .and_then(|status| status["id"].as_str())
        .unwrap()
        .to_owned()
}

/// Moves a task to a status (a completion, or a reopening).
pub async fn set_status(client: &Client, task_id: &str, status_id: &str) {
    client
        .patch(&tasks::task(task_id), json!({ "status_id": status_id }))
        .await
        .assert_status(200);
}

/// The series of a task, as the API returns it.
pub async fn series_of(client: &Client, task_id: &str) -> Value {
    let response = client.get(&recurrence_of(task_id)).await;
    response.assert_status(200);
    response.body
}
