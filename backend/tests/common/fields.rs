//! Helpers for custom field tests.

use serde_json::{Value, json};

use super::Client;

/// A group's fields (list and create).
pub fn fields_of(group_id: &str) -> String {
    format!("/api/v1/groups/{group_id}/fields")
}

pub fn field(id: &str) -> String {
    format!("/api/v1/fields/{id}")
}

/// A task's value of a field.
pub fn value_of(task_id: &str, field_id: &str) -> String {
    format!("/api/v1/tasks/{task_id}/fields/{field_id}")
}

/// Creates a field as `manager` and returns it.
pub async fn create(
    manager: &Client,
    group_id: &str,
    name: &str,
    kind: &str,
    options: &[&str],
) -> Value {
    let options: Vec<Value> = options.iter().map(|name| json!({ "name": name })).collect();
    let response = manager
        .post(
            &fields_of(group_id),
            json!({ "name": name, "kind": kind, "options": options }),
        )
        .await;
    response.assert_status(201);
    response.body
}

/// The id of the option called `name` in a field response.
pub fn option_id(field: &Value, name: &str) -> String {
    field["options"]
        .as_array()
        .unwrap()
        .iter()
        .find(|option| option["name"] == name)
        .and_then(|option| option["id"].as_str())
        .unwrap()
        .to_owned()
}

/// The value of `field_id` in a task response, or `Value::Null`.
pub fn value_in(task: &Value, field_id: &str) -> Value {
    task["fields"]
        .as_array()
        .unwrap()
        .iter()
        .find(|entry| entry["field_id"] == field_id)
        .map(|entry| entry["value"].clone())
        .unwrap_or(Value::Null)
}

/// The `id` of a response object.
pub fn id(value: &Value) -> String {
    value["id"].as_str().unwrap().to_owned()
}

/// The `name` of every item of a list response.
pub fn names(response: &Value) -> Vec<&str> {
    response["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|item| item["name"].as_str().unwrap())
        .collect()
}
