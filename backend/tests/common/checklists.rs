//! Helpers for checklist tests.

use serde_json::Value;

/// A task's checklists (list and create).
pub fn checklists_of(task_id: &str) -> String {
    format!("/api/v1/tasks/{task_id}/checklists")
}

/// A checklist's items (create).
pub fn items_of(checklist_id: &str) -> String {
    format!("/api/v1/checklists/{checklist_id}/items")
}

/// One checklist item.
pub fn item(id: &str) -> String {
    format!("/api/v1/checklist-items/{id}")
}

/// The `text` of each item in an `items` array.
pub fn text_of(items: &Value) -> Vec<&str> {
    items
        .as_array()
        .unwrap()
        .iter()
        .map(|item| item["text"].as_str().unwrap())
        .collect()
}

/// The `id` of a response object.
pub fn str_id(value: &Value) -> String {
    value["id"].as_str().unwrap().to_owned()
}
