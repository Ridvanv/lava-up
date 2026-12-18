//! Helpers for tag tests.

use serde_json::{Value, json};

use super::Client;

/// A workspace's tag list (list and create).
pub fn tags_of(workspace_id: &str) -> String {
    format!("/api/v1/workspaces/{workspace_id}/tags")
}

pub fn tag(id: &str) -> String {
    format!("/api/v1/tags/{id}")
}

/// A tag carried by the workspace itself.
pub fn on_workspace(workspace_id: &str, tag_id: &str) -> String {
    format!("/api/v1/workspaces/{workspace_id}/applied-tags/{tag_id}")
}

/// A tag carried by a group.
pub fn on_group(group_id: &str, tag_id: &str) -> String {
    format!("/api/v1/groups/{group_id}/tags/{tag_id}")
}

/// Adds a tag (or gets the existing one) as `client`; returns its id.
pub async fn create(client: &Client, workspace_id: &str, name: &str) -> String {
    let response = client
        .post(&tags_of(workspace_id), json!({ "name": name }))
        .await;
    assert!(
        matches!(response.status, 200 | 201),
        "unexpected status {}: {}",
        response.status,
        response.body
    );
    response.body["id"].as_str().unwrap().to_owned()
}

/// The `name` of each tag in a list response or a `tags` array.
pub fn names(tags: &Value) -> Vec<&str> {
    tags.as_array()
        .unwrap()
        .iter()
        .map(|tag| tag["name"].as_str().unwrap())
        .collect()
}
