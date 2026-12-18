//! Response bodies for the tasks API.

use serde::Serialize;
use time::{Date, OffsetDateTime};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::{
    statuses::model::StatusCategory,
    tasks::{
        fields::model::FieldKind,
        model::{AssigneeLabel, PlainFieldValue, StatusLabel, Task, TaskKind, TaskPriority},
        values::serialize_optional_date,
    },
    workspaces::tags::dto::TagLabelResponse,
};

/// A task or subtask (a subtask has a `parent_task_id`).
#[derive(Serialize, ToSchema)]
pub struct TaskResponse {
    pub id: Uuid,
    /// The group key and the task number, e.g. `WEB-142`. Never changes.
    #[schema(example = "WEB-142")]
    pub key: String,
    pub number: i32,
    pub workspace_id: Uuid,
    pub group_id: Uuid,
    /// Set only on subtasks.
    pub parent_task_id: Option<Uuid>,
    /// 0 for top-level tasks, the parent's depth + 1 for subtasks (no limit).
    pub depth: i32,
    /// The sprint the task is planned in; `null` means the group's backlog.
    /// Subtasks always share their parent's sprint.
    pub sprint_id: Option<Uuid>,
    /// The epic the task belongs to; subtasks share their parent's epic.
    pub epic_id: Option<Uuid>,
    pub title: String,
    /// Markdown.
    pub description: Option<String>,
    pub kind: TaskKind,
    pub status: TaskStatusResponse,
    pub priority: Option<TaskPriority>,
    /// The estimate; `null` when not estimated.
    pub story_points: Option<i32>,
    /// `YYYY-MM-DD`.
    #[serde(serialize_with = "serialize_optional_date")]
    #[schema(value_type = Option<String>, format = Date)]
    pub start_date: Option<Date>,
    /// `YYYY-MM-DD`.
    #[serde(serialize_with = "serialize_optional_date")]
    #[schema(value_type = Option<String>, format = Date)]
    pub due_date: Option<Date>,
    /// Order among siblings (ascending). Only the order is meaningful.
    pub position: i64,
    /// Number of non-archived direct subtasks.
    pub subtask_count: i64,
    /// Story points of all non-archived subtasks, at any depth (the task's own `story_points`
    /// not included). A parent shows `story_points + subtask_points`, like ClickUp.
    pub subtask_points: i64,
    /// Progress of the task's checklists.
    pub checklist: ChecklistSummaryResponse,
    /// Files on the task and its comments.
    pub attachment_count: i64,
    /// Alphabetical by display name.
    pub assignees: Vec<AssigneeResponse>,
    /// Alphabetical.
    pub tags: Vec<TagLabelResponse>,
    /// Values of the group's active custom fields, in field order (fields
    /// without a value are left out).
    pub fields: Vec<TaskFieldValueResponse>,
    /// Groups/lists this canonical task is symbolically linked into.
    pub linked_group_ids: Vec<Uuid>,
    /// True when this task's home group differs from the listing/group context.
    pub is_linked: bool,
    pub created_by: Option<Uuid>,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339")]
    pub updated_at: OffsetDateTime,
    /// Set while the task is archived.
    #[serde(with = "time::serde::rfc3339::option")]
    pub archived_at: Option<OffsetDateTime>,
}

/// The task's status, so a task can be shown without loading its group's
/// workflow.
#[derive(Serialize, ToSchema)]
pub struct TaskStatusResponse {
    pub id: Uuid,
    pub name: String,
    pub color: String,
    pub category: StatusCategory,
}

/// A task's value of one custom field.
#[derive(Serialize, ToSchema)]
pub struct TaskFieldValueResponse {
    pub field_id: Uuid,
    pub kind: FieldKind,
    pub value: PlainFieldValue,
}

/// How many checklist items of a task are done.
#[derive(Serialize, ToSchema)]
pub struct ChecklistSummaryResponse {
    pub done: i64,
    pub total: i64,
}

#[derive(Serialize, ToSchema)]
pub struct AssigneeResponse {
    pub user_id: Uuid,
    pub display_name: String,
}

impl From<Task> for TaskResponse {
    fn from(task: Task) -> Self {
        Self {
            id: task.id,
            key: task.key,
            number: task.number,
            workspace_id: task.workspace_id,
            group_id: task.group_id,
            parent_task_id: task.parent_task_id,
            depth: task.depth,
            sprint_id: task.sprint_id,
            epic_id: task.epic_id,
            title: task.title,
            description: task.description,
            kind: task.kind,
            status: task.status.0.into(),
            priority: task.priority,
            story_points: task.story_points,
            start_date: task.start_date,
            due_date: task.due_date,
            position: task.position,
            subtask_count: task.subtask_count,
            subtask_points: task.subtask_points,
            attachment_count: task.attachment_count,
            checklist: ChecklistSummaryResponse {
                done: task.checklist_done,
                total: task.checklist_total,
            },
            assignees: task.assignees.0.into_iter().map(Into::into).collect(),
            tags: task.tags.0.into_iter().map(Into::into).collect(),
            fields: task
                .fields
                .0
                .into_iter()
                .map(|stored| TaskFieldValueResponse {
                    field_id: stored.field_id,
                    kind: stored.kind,
                    value: stored.value,
                })
                .collect(),
            linked_group_ids: Vec::new(),
            is_linked: false,
            created_by: task.created_by,
            created_at: task.created_at,
            updated_at: task.updated_at,
            archived_at: task.archived_at,
        }
    }
}

impl From<StatusLabel> for TaskStatusResponse {
    fn from(status: StatusLabel) -> Self {
        Self {
            id: status.id,
            name: status.name,
            color: status.color,
            category: status.category,
        }
    }
}

impl From<AssigneeLabel> for AssigneeResponse {
    fn from(assignee: AssigneeLabel) -> Self {
        Self {
            user_id: assignee.user_id,
            display_name: assignee.display_name,
        }
    }
}
