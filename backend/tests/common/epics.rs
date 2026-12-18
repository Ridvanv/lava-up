//! Helpers for epic tests.

use serde_json::{Value, json};

use super::Client;

/// A group's epics (list and create).
pub fn epics_of(group_id: &str) -> String {
    format!("/api/v1/groups/{group_id}/epics")
}

pub fn epic(id: &str) -> String {
    format!("/api/v1/epics/{id}")
}

/// The epic of a task.
pub fn task_epic(task_id: &str) -> String {
    format!("/api/v1/tasks/{task_id}/epic")
}

/// Creates an epic as `manager`; returns its id.
pub async fn create(manager: &Client, group_id: &str, name: &str) -> String {
    let response = manager
        .post(&epics_of(group_id), json!({ "name": name }))
        .await;
    response.assert_status(201);
    response.body["id"].as_str().unwrap().to_owned()
}

/// Puts a task into an epic (`None`: out of its epic) as `manager`; returns the task.
pub async fn set(manager: &Client, task_id: &str, epic_id: Option<&str>) -> Value {
    let response = manager
        .put(&task_epic(task_id), json!({ "epic_id": epic_id }))
        .await;
    response.assert_status(200);
    response.body
}

/// The epic's `progress` object.
pub async fn progress(client: &Client, epic_id: &str) -> Value {
    let response = client.get(&epic(epic_id)).await;
    response.assert_status(200);
    response.body["progress"].clone()
}
