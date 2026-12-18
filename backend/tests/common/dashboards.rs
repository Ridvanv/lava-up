use serde_json::{Value, json};

use super::Client;

pub fn dashboards_of(workspace_id: &str) -> String {
    format!("/api/v1/workspaces/{workspace_id}/dashboards")
}

pub fn dashboard(id: &str) -> String {
    format!("/api/v1/dashboards/{id}")
}

pub fn archive(id: &str) -> String {
    format!("/api/v1/dashboards/{id}/archive")
}

pub fn restore(id: &str) -> String {
    format!("/api/v1/dashboards/{id}/restore")
}

pub fn widgets_of(id: &str) -> String {
    format!("/api/v1/dashboards/{id}/widgets")
}

pub fn widget(id: &str) -> String {
    format!("/api/v1/widgets/{id}")
}

pub fn layout(id: &str) -> String {
    format!("/api/v1/dashboards/{id}/layout")
}

pub fn data(id: &str) -> String {
    format!("/api/v1/dashboards/{id}/data")
}

pub fn widget_data(id: &str) -> String {
    format!("/api/v1/widgets/{id}/data")
}

/// Creates a dashboard and returns its id.
pub async fn create(
    client: &Client,
    workspace_id: &str,
    name: &str,
    visibility: &str,
    group_id: Option<&str>,
) -> String {
    let response = client
        .post(
            &dashboards_of(workspace_id),
            json!({ "name": name, "visibility": visibility, "group_id": group_id }),
        )
        .await;
    response.assert_status(200);
    response.body["id"].as_str().unwrap().to_owned()
}

/// Creates a widget with a grid position and returns its id.
pub async fn add(
    client: &Client,
    dashboard_id: &str,
    kind: &str,
    title: &str,
    column: i32,
    configuration: Value,
) -> String {
    let response = client
        .post(
            &widgets_of(dashboard_id),
            json!({
                "kind": kind,
                "title": title,
                "layout": { "x": column, "y": 0, "width": 4, "height": 3 },
                "configuration": configuration,
            }),
        )
        .await;
    response.assert_status(200);
    response.body["id"].as_str().unwrap().to_owned()
}

pub fn note(markdown: &str) -> Value {
    json!({ "kind": "note", "markdown": markdown })
}

pub fn group_scope(group_id: &str) -> Value {
    json!({ "kind": "group", "id": group_id })
}

pub fn workspace_scope(workspace_id: &str) -> Value {
    json!({ "kind": "workspace", "id": workspace_id })
}

/// Finds one computed widget by id in a dashboard data response.
pub fn computed<'a>(response: &'a Value, widget_id: &str) -> &'a Value {
    response["widgets"]
        .as_array()
        .unwrap()
        .iter()
        .find(|item| item["widget_id"] == widget_id)
        .unwrap()
}

/// The ids of saved widgets, in grid order. Accepts both a dashboard detail
/// object and the bare array returned by the layout endpoint.
pub fn saved_ids(response: &Value) -> Vec<String> {
    let widgets = if response.is_array() {
        response.as_array().unwrap()
    } else {
        response["widgets"].as_array().unwrap()
    };
    widgets
        .iter()
        .map(|item| item["id"].as_str().unwrap().to_owned())
        .collect()
}
