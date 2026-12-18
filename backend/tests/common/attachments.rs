//! Helpers for attachment tests.

use serde_json::Value;

use super::Client;

/// The smallest valid PNG signature plus some bytes.
pub const PNG: &[u8] = b"\x89PNG\r\n\x1a\n\x00\x00\x00\rIHDR";

pub fn task_files(task_id: &str, filename: &str) -> String {
    format!("/api/v1/tasks/{task_id}/attachments?filename={filename}")
}

pub fn comment_files(comment_id: &str, filename: &str) -> String {
    format!("/api/v1/comments/{comment_id}/attachments?filename={filename}")
}

pub fn attachment(id: &str) -> String {
    format!("/api/v1/attachments/{id}")
}

pub fn content(id: &str) -> String {
    format!("/api/v1/attachments/{id}/content")
}

/// Uploads `bytes` to a task as `client`; returns the attachment.
pub async fn upload(client: &Client, task_id: &str, filename: &str, bytes: &[u8]) -> Value {
    let response = client
        .post_bytes(&task_files(task_id, filename), bytes.to_vec())
        .await;
    response.assert_status(201);
    response.body
}

/// A response header as text.
pub fn header<'a>(response: &'a super::client::TestResponse, name: &str) -> &'a str {
    response.headers.get(name).unwrap().to_str().unwrap()
}
