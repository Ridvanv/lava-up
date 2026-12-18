//! Helpers for docs and search tests.

use serde_json::{Value, json};

use super::Client;

pub fn workspace_docs(workspace_id: &str) -> String {
    format!("/api/v1/workspaces/{workspace_id}/docs")
}

pub fn doc(id: &str) -> String {
    format!("/api/v1/docs/{id}")
}

pub fn doc_pages(doc_id: &str) -> String {
    format!("/api/v1/docs/{doc_id}/pages")
}

pub fn page(id: &str) -> String {
    format!("/api/v1/pages/{id}")
}

pub fn page_action(id: &str, action: &str) -> String {
    format!("/api/v1/pages/{id}/{action}")
}

pub fn revisions(page_id: &str) -> String {
    format!("/api/v1/pages/{page_id}/revisions")
}

pub fn revision(page_id: &str, version: i64) -> String {
    format!("/api/v1/pages/{page_id}/revisions/{version}")
}

pub fn revision_restore(page_id: &str, version: i64) -> String {
    format!("/api/v1/pages/{page_id}/revisions/{version}/restore")
}

pub fn page_files(page_id: &str, filename: &str) -> String {
    format!("/api/v1/pages/{page_id}/attachments?filename={filename}")
}

pub fn page_file_list(page_id: &str) -> String {
    format!("/api/v1/pages/{page_id}/attachments")
}

pub fn backlinks(task_id: &str) -> String {
    format!("/api/v1/tasks/{task_id}/doc-pages")
}

pub fn search(workspace_id: &str, query: &str) -> String {
    format!("/api/v1/workspaces/{workspace_id}/search?q={query}")
}

pub fn id(value: &Value) -> String {
    value["id"].as_str().unwrap().to_owned()
}

/// Creates a doc (in `group_id`, or in the workspace) and returns it.
pub async fn create_doc(
    client: &Client,
    workspace_id: &str,
    name: &str,
    group_id: Option<&str>,
) -> Value {
    let body = match group_id {
        Some(group) => json!({ "name": name, "group_id": group }),
        None => json!({ "name": name }),
    };
    let response = client.post(&workspace_docs(workspace_id), body).await;
    response.assert_status(201);
    response.body
}

/// Creates a page and returns it.
pub async fn create_page(client: &Client, doc_id: &str, title: &str, body: &str) -> Value {
    let response = client
        .post(&doc_pages(doc_id), json!({ "title": title, "body": body }))
        .await;
    response.assert_status(201);
    response.body
}

/// Creates a child page under `parent_id` and returns it.
pub async fn create_child(client: &Client, doc_id: &str, parent_id: &str, title: &str) -> Value {
    let response = client
        .post(
            &doc_pages(doc_id),
            json!({ "title": title, "parent_page_id": parent_id }),
        )
        .await;
    response.assert_status(201);
    response.body
}

/// The `title` of every item in a list response.
pub fn titles(list: &Value) -> Vec<String> {
    list["items"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|item| item["title"].as_str().map(str::to_owned))
        .collect()
}
