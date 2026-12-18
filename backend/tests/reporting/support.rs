//! Assertions shared by the reporting tests.

#![allow(
    clippy::unwrap_used,
    reason = "a panic in a test helper is a test failure"
)]

use serde_json::{Value, json};

pub fn counts(
    not_started: i64,
    active: i64,
    completed: i64,
    cancelled: i64,
    percent: i64,
) -> Value {
    json!({ "not_started": not_started, "active": active, "completed": completed,
            "cancelled": cancelled, "percent": percent })
}

pub fn number_field(overview: &Value, name: &str) -> Value {
    overview["fields"]["numbers"]
        .as_array()
        .unwrap()
        .iter()
        .find(|field| field["name"] == name)
        .cloned()
        .unwrap_or(Value::Null)
}

pub fn dropdown_count(overview: &Value, name: &str) -> i64 {
    overview["fields"]["dropdowns"]
        .as_array()
        .unwrap()
        .iter()
        .find(|option| option["option_name"] == name)
        .and_then(|option| option["count"].as_i64())
        .unwrap_or(-1)
}
