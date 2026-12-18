//! Helpers for sprint tests.

use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use super::{Client, tasks};

/// A group's sprints (list and create).
pub fn sprints_of(group_id: &str) -> String {
    format!("/api/v1/groups/{group_id}/sprints")
}

pub fn sprint(id: &str) -> String {
    format!("/api/v1/sprints/{id}")
}

pub fn start(id: &str) -> String {
    format!("/api/v1/sprints/{id}/start")
}

pub fn complete(id: &str) -> String {
    format!("/api/v1/sprints/{id}/complete")
}

/// Planning tasks into a sprint.
pub fn sprint_tasks(id: &str) -> String {
    format!("/api/v1/sprints/{id}/tasks")
}

/// Returning tasks of a group to its backlog.
pub fn backlog_of(group_id: &str) -> String {
    format!("/api/v1/groups/{group_id}/backlog")
}

/// Plans a two-week sprint led by `lead_id` as `manager`; returns its id.
pub async fn create(manager: &Client, group_id: &str, name: &str, lead_id: Uuid) -> String {
    let response = manager
        .post(
            &sprints_of(group_id),
            json!({
                "name": name,
                "start_date": "2026-11-23",
                "end_date": "2026-12-04",
                "lead_id": lead_id,
            }),
        )
        .await;
    response.assert_status(201);
    response.body["id"].as_str().unwrap().to_owned()
}

/// Plans and starts a sprint; returns its id.
pub async fn create_active(manager: &Client, group_id: &str, name: &str, lead_id: Uuid) -> String {
    let id = create(manager, group_id, name, lead_id).await;
    manager
        .post(&start(&id), json!({}))
        .await
        .assert_status(200);
    id
}

/// Puts a top-level task into a sprint directly in the database, skipping
/// the API checks; its subtasks follow.
pub async fn put_in_sprint(db: &PgPool, task_id: &str, sprint_id: &str) {
    let task_id: Uuid = task_id.parse().unwrap();
    let sprint_id: Uuid = sprint_id.parse().unwrap();
    sqlx::query!(
        "UPDATE tasks.tasks SET sprint_id = $2 WHERE id = $1",
        task_id,
        sprint_id
    )
    .execute(db)
    .await
    .unwrap();
}

/// The task's `sprint_id` as the API reports it (`Value::Null` for the backlog).
pub async fn sprint_of(client: &Client, task_id: &str) -> Value {
    let response = client.get(&tasks::task(task_id)).await;
    response.assert_status(200);
    response.body["sprint_id"].clone()
}

/// Creates a subtask of `parent` with the given status; returns its id.
pub async fn subtask_with_status(
    client: &Client,
    group_id: &str,
    parent: &str,
    status_id: &str,
) -> String {
    let body = json!({ "title": "Sub", "parent_task_id": parent, "status_id": status_id });
    tasks::create_with(client, group_id, body).await["id"]
        .as_str()
        .unwrap()
        .to_owned()
}

/// `details` of every `sprint_changed` activity entry, in task creation order.
pub async fn sprint_activity(db: &PgPool) -> Vec<Value> {
    sqlx::query_scalar!(
        "SELECT details FROM tasks.task_activity WHERE kind = 'sprint_changed' ORDER BY task_id"
    )
    .fetch_all(db)
    .await
    .unwrap()
}
