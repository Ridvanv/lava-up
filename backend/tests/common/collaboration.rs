//! Helpers for comment, watcher, history and link tests.

use serde_json::{Value, json};

use super::Client;

pub fn comments_of(task_id: &str) -> String {
    format!("/api/v1/tasks/{task_id}/comments")
}

pub fn comment(id: &str) -> String {
    format!("/api/v1/comments/{id}")
}

pub fn watchers_of(task_id: &str) -> String {
    format!("/api/v1/tasks/{task_id}/watchers")
}

pub fn activity_of(task_id: &str) -> String {
    format!("/api/v1/tasks/{task_id}/activity")
}

pub fn links_of(task_id: &str) -> String {
    format!("/api/v1/tasks/{task_id}/dependency-links")
}

/// Comments as `client`; returns the response body.
pub async fn add_comment(client: &Client, task_id: &str, body: &str) -> Value {
    let response = client
        .post(&comments_of(task_id), json!({ "body": body }))
        .await;
    response.assert_status(201);
    response.body
}

/// The `user_id` of every item of a list response.
pub fn user_ids(list: &Value) -> Vec<String> {
    list["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|item| item["user_id"].as_str().unwrap().to_owned())
        .collect()
}

/// The `kind` of every entry of the task's history, oldest first.
pub async fn activity_kinds(client: &Client, task_id: &str) -> Vec<String> {
    let response = client
        .get(&format!("{}?limit=100", activity_of(task_id)))
        .await;
    response.assert_status(200);
    response.body["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|entry| entry["kind"].as_str().unwrap().to_owned())
        .collect()
}
