//! Helpers for group tests.

use serde_json::json;
use uuid::Uuid;

use super::Client;

/// The group overview (list and create) of a workspace.
pub fn groups_of(workspace_id: &str) -> String {
    format!("/api/v1/workspaces/{workspace_id}/groups")
}

pub fn group(id: &str) -> String {
    format!("/api/v1/groups/{id}")
}

pub fn group_member(id: &str, user_id: impl std::fmt::Display) -> String {
    format!("/api/v1/groups/{id}/members/{user_id}")
}

/// A group key no other test group uses: `G` plus 9 random letters and digits.
pub fn unique_key() -> String {
    let random = Uuid::now_v7().simple().to_string().to_ascii_uppercase();
    format!("G{}", &random[random.len() - 9..])
}

/// Creates a group (with a unique key) as `manager` and returns its id.
pub async fn create(manager: &Client, workspace_id: &str, name: &str) -> String {
    create_with_key(manager, workspace_id, name, &unique_key()).await
}

/// Creates a group with the given task key prefix and returns its id.
pub async fn create_with_key(
    manager: &Client,
    workspace_id: &str,
    name: &str,
    key: &str,
) -> String {
    let response = manager
        .post(
            &groups_of(workspace_id),
            json!({ "name": name, "key": key }),
        )
        .await;
    response.assert_status(201);
    response.body["id"].as_str().unwrap().to_owned()
}

/// Adds a user to a workspace, as an admin.
pub async fn join_workspace(admin: &Client, workspace_id: &str, user_id: impl std::fmt::Display) {
    admin
        .put(
            &format!("/api/v1/workspaces/{workspace_id}/members/{user_id}"),
            json!({}),
        )
        .await
        .assert_status(204);
}

/// Adds a user to a group, as a group manager.
pub async fn join_group(manager: &Client, id: &str, user_id: impl std::fmt::Display) {
    manager
        .put(&group_member(id, user_id), json!({}))
        .await
        .assert_status(204);
}
