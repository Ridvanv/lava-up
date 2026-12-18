//! Task domain types.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::types::Json;
use time::{Date, OffsetDateTime};
use utoipa::ToSchema;
use uuid::Uuid;

use super::fields::model::FieldKind;
use crate::{statuses::model::StatusCategory, workspaces::tags::model::TagLabel};

mod activity;
pub use activity::*;

/// What kind of work item a task is. Stored as `task_kind`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema, sqlx::Type)]
#[sqlx(type_name = "tasks.task_kind", rename_all = "snake_case")]
#[serde(rename_all = "snake_case")]
pub enum TaskKind {
    Task,
    Milestone,
}

/// How urgent a task is. Stored as `task_priority`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema, sqlx::Type)]
#[sqlx(type_name = "tasks.task_priority", rename_all = "snake_case")]
#[serde(rename_all = "snake_case")]
pub enum TaskPriority {
    Urgent,
    High,
    Normal,
    Low,
}

impl TaskPriority {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Urgent => "urgent",
            Self::High => "high",
            Self::Normal => "normal",
            Self::Low => "low",
        }
    }
}
/// A unit of work in a group. A subtask is a task with a parent; everything
/// else about it is the same.
#[derive(Debug, Clone)]
pub struct Task {
    pub id: Uuid,
    pub workspace_id: Uuid,
    pub group_id: Uuid,
    /// The group's key and the task's number, e.g. `WEB-142`.
    pub key: String,
    pub number: i32,
    /// Set only on subtasks.
    pub parent_task_id: Option<Uuid>,
    /// 0 for top-level tasks, the parent's depth + 1 for subtasks.
    pub depth: i32,
    /// The sprint the task is planned in; `None` is the group's backlog.
    /// Subtasks always share their parent's sprint (kept by the database).
    pub sprint_id: Option<Uuid>,
    /// The epic the task belongs to. Subtasks always share their parent's
    /// epic (kept by the database).
    pub epic_id: Option<Uuid>,
    pub title: String,
    /// Markdown.
    pub description: Option<String>,
    pub kind: TaskKind,
    pub status_id: Uuid,
    pub status: Json<StatusLabel>,
    pub priority: Option<TaskPriority>,
    /// The estimate, from the workspace's point scale when it was set.
    pub story_points: Option<i32>,
    pub start_date: Option<Date>,
    pub due_date: Option<Date>,
    /// Order among siblings (gap-based; see the tasks table).
    pub position: i64,
    /// Non-archived direct subtasks.
    pub subtask_count: i64,
    /// Story points of every non-archived descendant (not the task's own).
    pub subtask_points: i64,
    /// Checklist items of the task that are done, and all of them.
    pub checklist_done: i64,
    pub checklist_total: i64,
    /// Files on the task and its comments.
    pub attachment_count: i64,
    pub assignees: Json<Vec<AssigneeLabel>>,
    pub tags: Json<Vec<TagLabel>>,
    /// Values of the group's active custom fields, in field order.
    pub fields: Json<Vec<TaskFieldValue>>,
    pub created_by: Option<Uuid>,
    pub created_at: OffsetDateTime,
    pub updated_at: OffsetDateTime,
    /// Set while the task is archived (soft-deleted).
    pub archived_at: Option<OffsetDateTime>,
}

impl Task {
    pub fn is_archived(&self) -> bool {
        self.archived_at.is_some()
    }

    pub fn is_assigned_to(&self, user_id: Uuid) -> bool {
        self.assignees
            .iter()
            .any(|assignee| assignee.user_id == user_id)
    }

    pub fn retain_visible_fields(&mut self, visible: &std::collections::HashSet<Uuid>) {
        self.fields.0.retain(|f| visible.contains(&f.field_id));
    }
}

/// The short form of a task's status, built by SQL with the task.
#[derive(Debug, Clone, Deserialize)]
pub struct StatusLabel {
    pub id: Uuid,
    pub name: String,
    pub color: String,
    pub category: StatusCategory,
}

/// A task's value of one custom field, built by SQL with the task.
#[derive(Debug, Clone, Deserialize)]
pub struct TaskFieldValue {
    pub field_id: Uuid,
    pub kind: FieldKind,
    pub value: PlainFieldValue,
    /// The stored sort key (sortable kinds only); used for cursors.
    pub sort_key: Option<i64>,
}

/// A field value in JSON: a string (text, URL, email, date `YYYY-MM-DD`,
/// dropdown option id, user id), a number, a boolean (checkbox) or a list of
/// option ids (labels). Read the field's `kind` to interpret it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(untagged)]
pub enum PlainFieldValue {
    Checkbox(bool),
    Number(f64),
    Labels(Vec<Uuid>),
    Text(String),
}

/// Someone a task is assigned to, built by SQL with the task.
#[derive(Debug, Clone, Deserialize)]
pub struct AssigneeLabel {
    pub user_id: Uuid,
    pub display_name: String,
}
