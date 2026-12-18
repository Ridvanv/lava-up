//! Helpers for task tests.

use serde_json::{Value, json};

use super::{Client, groups, workspaces};

/// A group's tasks (list and create).
pub fn tasks_of(group_id: &str) -> String {
    format!("/api/v1/groups/{group_id}/tasks")
}

pub fn task(id: &str) -> String {
    format!("/api/v1/tasks/{id}")
}

pub fn assignee(task_id: &str, user_id: impl std::fmt::Display) -> String {
    format!("/api/v1/tasks/{task_id}/assignees/{user_id}")
}

pub fn task_tag(task_id: &str, tag_id: &str) -> String {
    format!("/api/v1/tasks/{task_id}/tags/{tag_id}")
}

pub fn by_key(workspace_id: &str, key: &str) -> String {
    format!("/api/v1/workspaces/{workspace_id}/tasks/{key}")
}

pub const MY_TASKS: &str = "/api/v1/me/tasks";

/// A workspace (with a unique name) and one group keyed `WEB` in it, created
/// by `admin`.
pub struct Board {
    pub workspace: String,
    pub group: String,
}

impl Board {
    pub async fn new(admin: &Client) -> Self {
        let name = format!("Workspace {}", groups::unique_key());
        let workspace = workspaces::create(admin, &name).await;
        let group = groups::create_with_key(admin, &workspace, "Web", "WEB").await;
        Self { workspace, group }
    }

    /// Makes a user a member of the workspace and the group.
    pub async fn join(&self, admin: &Client, user_id: impl std::fmt::Display + Copy) {
        groups::join_workspace(admin, &self.workspace, user_id).await;
        groups::join_group(admin, &self.group, user_id).await;
    }
}

/// Creates a task with `body` (merged over a title) and returns it.
pub async fn create_with(client: &Client, group_id: &str, body: Value) -> Value {
    let mut request = json!({ "title": "A task" });
    if let (Some(request), Value::Object(extra)) = (request.as_object_mut(), body) {
        request.extend(extra);
    }
    let response = client.post(&tasks_of(group_id), request).await;
    response.assert_status(201);
    response.body
}

/// Creates a task with this title and returns its id.
pub async fn create(client: &Client, group_id: &str, title: &str) -> String {
    let created = create_with(client, group_id, json!({ "title": title })).await;
    id(&created)
}

/// The `id` of a task in a response.
pub fn id(task: &Value) -> String {
    task["id"].as_str().unwrap().to_owned()
}

/// The `title` of every item of a list response.
pub fn titles(response: &Value) -> Vec<String> {
    response["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|item| item["title"].as_str().unwrap().to_owned())
        .collect()
}

/// Every title of a list, following `next_cursor` with pages of `limit`.
pub async fn all_titles(client: &Client, path: &str, limit: u32) -> Vec<String> {
    let separator = if path.contains('?') { '&' } else { '?' };
    let mut collected = Vec::new();
    let mut cursor: Option<String> = None;
    loop {
        let mut url = format!("{path}{separator}limit={limit}");
        if let Some(cursor) = &cursor {
            url.push_str(&format!("&cursor={cursor}"));
        }
        let response = client.get(&url).await;
        response.assert_status(200);
        collected.extend(titles(&response.body));
        match response.body["next_cursor"].as_str() {
            Some(next) => cursor = Some(next.to_owned()),
            None => return collected,
        }
    }
}

/// Assigns a user to the task (as a manager, who may do so).
pub async fn assignee_add(manager: &Client, task_id: &str, user_id: impl std::fmt::Display) {
    manager
        .put(&assignee(task_id, user_id), json!({}))
        .await
        .assert_status(200);
}
