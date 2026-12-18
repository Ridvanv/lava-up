//! Helpers for time tracking tests.

use serde_json::{Value, json};

use super::Client;

pub const MY_ENTRIES: &str = "/api/v1/me/time-entries";
pub const MY_TOTALS: &str = "/api/v1/me/time-totals";

pub fn task_entries(task_id: &str) -> String {
    format!("/api/v1/tasks/{task_id}/time-entries")
}

pub fn timer(task_id: &str) -> String {
    format!("/api/v1/tasks/{task_id}/timer")
}

pub fn summary(task_id: &str) -> String {
    format!("/api/v1/tasks/{task_id}/time")
}

pub fn estimate(task_id: &str) -> String {
    format!("/api/v1/tasks/{task_id}/time-estimate")
}

pub fn entry(id: &str) -> String {
    format!("/api/v1/time-entries/{id}")
}

pub fn stop(id: &str) -> String {
    format!("/api/v1/time-entries/{id}/stop")
}

pub fn time_zone(workspace_id: &str) -> String {
    format!("/api/v1/workspaces/{workspace_id}/time-zone")
}

/// Logs a finished entry of `seconds` from `started_at` (RFC 3339) and returns
/// the created body.
pub async fn log(client: &Client, task_id: &str, started_at: &str, seconds: i64) -> Value {
    let response = client
        .post(
            &task_entries(task_id),
            json!({ "started_at": started_at, "duration_seconds": seconds }),
        )
        .await;
    response.assert_status(201);
    response.body
}

/// Starts a timer on the task and returns the created entry.
pub async fn start(client: &Client, task_id: &str) -> Value {
    let response = client.post(&timer(task_id), json!({})).await;
    response.assert_status(201);
    response.body
}

pub fn id(entry: &Value) -> String {
    entry["id"].as_str().unwrap().to_owned()
}

/// The entry of `user_id` in a list response, if any.
pub fn entry_of<'a>(list: &'a Value, user_id: &str) -> Option<&'a Value> {
    list["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|item| item["user_id"] == user_id)
}
