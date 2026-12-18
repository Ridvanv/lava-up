//! The rows a delivery document is written from.

use serde_json::Value;
use time::Date;
use uuid::Uuid;

/// A task in scope, with its work notes (JSON array) and logged time.
pub(super) struct TaskRow {
    pub key: String,
    pub title: String,
    pub description: Option<String>,
    pub is_subtask: bool,
    pub status_name: String,
    pub status_category: String,
    pub story_points: Option<i32>,
    pub sprint_name: Option<String>,
    pub assignees: String,
    pub logged_minutes: i64,
    pub work_notes: Value,
}

/// A chosen sprint.
pub(super) struct SprintRow {
    pub id: Uuid,
    pub name: String,
    pub goal: Option<String>,
    pub start_date: Date,
    pub end_date: Date,
    pub status: String,
}
