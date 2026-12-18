//! Helpers for status tests.

use serde_json::{Value, json};

use super::{Client, groups, workspaces};

/// A group's statuses (list and create).
pub fn statuses_of(group_id: &str) -> String {
    format!("/api/v1/groups/{group_id}/statuses")
}

pub fn status(id: &str) -> String {
    format!("/api/v1/statuses/{id}")
}

/// Creates a workspace and a group in it as `admin`; returns the group id.
pub async fn group(admin: &Client) -> String {
    let workspace = workspaces::create(admin, "Engineering").await;
    groups::create(admin, &workspace, "Backend").await
}

/// The group's active statuses, in board order.
pub async fn list(client: &Client, group_id: &str) -> Vec<Value> {
    let response = client.get(&statuses_of(group_id)).await;
    response.assert_status(200);
    response.body["items"].as_array().unwrap().clone()
}

/// The `name` of each status.
pub fn names(statuses: &[Value]) -> Vec<&str> {
    statuses
        .iter()
        .map(|status| status["name"].as_str().unwrap())
        .collect()
}

/// The id of the status called `name`.
pub fn id_of<'a>(statuses: &'a [Value], name: &str) -> &'a str {
    statuses
        .iter()
        .find(|status| status["name"] == name)
        .and_then(|status| status["id"].as_str())
        .unwrap()
}

/// Adds a status as `manager`; returns the response body.
pub async fn create(manager: &Client, group_id: &str, name: &str, category: &str) -> Value {
    let response = manager
        .post(
            &statuses_of(group_id),
            json!({ "name": name, "color": "#ef4444", "category": category }),
        )
        .await;
    response.assert_status(201);
    response.body
}
