//! Helpers for workspace tests.

use serde_json::{Value, json};

use super::Client;

pub const WORKSPACES: &str = "/api/v1/workspaces";

/// Creates a workspace as `admin` and returns its id.
pub async fn create(admin: &Client, name: &str) -> String {
    let response = admin.post(WORKSPACES, json!({ "name": name })).await;
    response.assert_status(201);
    response.body["id"].as_str().unwrap().to_owned()
}

/// The `name` of every item in a list response.
pub fn names(response: &Value) -> Vec<&str> {
    response["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|item| item["name"].as_str().unwrap())
        .collect()
}

/// The team space (one per instance, holding the planning).
pub const TEAM: &str = "/api/v1/team";

/// Creates the team space "Lava Team" as `admin`; returns (workspace id, planning group id).
pub async fn create_team(admin: &Client) -> (String, String) {
    let created = admin.post(TEAM, json!({ "name": "Lava Team" })).await;
    created.assert_status(201);
    let workspace = created.body["workspace_id"].as_str().unwrap().to_owned();
    let group = created.body["planning_group_id"]
        .as_str()
        .unwrap()
        .to_owned();
    (workspace, group)
}
