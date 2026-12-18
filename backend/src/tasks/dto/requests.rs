//! Request bodies for the tasks API, parsed into validated commands.

use serde::Deserialize;
use time::Date;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::{
    error::{AppError, AppResult},
    http::extract::present,
    tasks::{
        model::{TaskKind, TaskPriority},
        service::{CreateTask, UpdateTask},
        values::{TaskDescription, TaskTitle, parse_date},
    },
    validation::Validator,
};

fn default_kind() -> TaskKind {
    TaskKind::Task
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct CreateTaskRequest {
    #[schema(example = "Fix the login redirect")]
    pub title: String,
    /// Markdown, up to 20,000 characters.
    pub description: Option<String>,
    /// `task` (default) or `milestone`.
    #[serde(default = "default_kind")]
    pub kind: TaskKind,
    /// Creates a subtask of this top-level task of the same group.
    pub parent_task_id: Option<Uuid>,
    /// An active status of the group; the group's default status when omitted.
    pub status_id: Option<Uuid>,
    pub priority: Option<TaskPriority>,
    /// One of the workspace's point values (`GET /workspaces/{id}/point-scale`).
    pub story_points: Option<i32>,
    /// `YYYY-MM-DD`; on or before `due_date`.
    #[schema(value_type = Option<String>, format = Date, example = "2026-11-19")]
    pub start_date: Option<String>,
    /// `YYYY-MM-DD`.
    #[schema(value_type = Option<String>, format = Date, example = "2026-11-30")]
    pub due_date: Option<String>,
}

impl CreateTaskRequest {
    pub fn into_command(self) -> AppResult<CreateTask> {
        let mut validator = Validator::default();
        let title = validator.check("title", TaskTitle::parse(&self.title));
        let description = match self.description.as_deref() {
            Some(raw) => validator.check("description", TaskDescription::parse(raw)),
            None => Some(None),
        };
        let start_date = optional_date(&mut validator, "start_date", self.start_date.as_deref());
        let due_date = optional_date(&mut validator, "due_date", self.due_date.as_deref());
        let (Some(title), Some(description), Some(start_date), Some(due_date)) =
            (title, description, start_date, due_date)
        else {
            return Err(validator.into_error());
        };
        if let (Some(start), Some(due)) = (start_date, due_date)
            && start > due
        {
            return Err(AppError::field(
                "due_date",
                "must be on or after start_date",
            ));
        }
        Ok(CreateTask {
            title,
            description,
            kind: self.kind,
            parent_task_id: self.parent_task_id,
            status_id: self.status_id,
            priority: self.priority,
            story_points: self.story_points,
            start_date,
            due_date,
        })
    }
}

/// Only the fields present are changed; `null` clears an optional field.
/// `"parent_task_id": null` makes a subtask a top-level task; changing the
/// parent needs `tasks.manage`.
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct UpdateTaskRequest {
    pub title: Option<String>,
    #[serde(default, deserialize_with = "present")]
    #[schema(value_type = Option<String>)]
    pub description: Option<Option<String>>,
    pub kind: Option<TaskKind>,
    /// Moves the task to this active status of its group.
    pub status_id: Option<Uuid>,
    #[serde(default, deserialize_with = "present")]
    #[schema(value_type = Option<TaskPriority>)]
    pub priority: Option<Option<TaskPriority>>,
    /// One of the workspace's point values; `null` removes the estimate.
    #[serde(default, deserialize_with = "present")]
    #[schema(value_type = Option<i32>)]
    pub story_points: Option<Option<i32>>,
    #[serde(default, deserialize_with = "present")]
    #[schema(value_type = Option<String>, format = Date)]
    pub start_date: Option<Option<String>>,
    #[serde(default, deserialize_with = "present")]
    #[schema(value_type = Option<String>, format = Date)]
    pub due_date: Option<Option<String>>,
    #[serde(default, deserialize_with = "present")]
    #[schema(value_type = Option<Uuid>)]
    pub parent_task_id: Option<Option<Uuid>>,
    /// What you did, when moving the task into a status that asks for a note (1 to 5000
    /// characters). Stored in the task's work log.
    pub work_note: Option<String>,
}

impl UpdateTaskRequest {
    pub fn into_command(self) -> AppResult<UpdateTask> {
        let mut validator = Validator::default();
        let title = match self.title.as_deref() {
            Some(raw) => validator.check("title", TaskTitle::parse(raw)).map(Some),
            None => Some(None),
        };
        let description = match self.description {
            Some(Some(raw)) => validator
                .check("description", TaskDescription::parse(&raw))
                .map(Some),
            Some(None) => Some(Some(None)),
            None => Some(None),
        };
        let start_date = nullable_date(&mut validator, "start_date", self.start_date);
        let due_date = nullable_date(&mut validator, "due_date", self.due_date);
        let work_note = validator.check("work_note", clean_work_note(self.work_note));
        let (Some(title), Some(description), Some(start_date), Some(due_date), Some(work_note)) =
            (title, description, start_date, due_date, work_note)
        else {
            return Err(validator.into_error());
        };
        Ok(UpdateTask {
            title,
            description,
            kind: self.kind,
            status_id: self.status_id,
            priority: self.priority,
            story_points: self.story_points,
            start_date,
            due_date,
            parent_task_id: self.parent_task_id,
            work_note,
        })
    }
}

/// A work note is trimmed, and 1 to 5000 characters when given.
pub fn clean_work_note(note: Option<String>) -> Result<Option<String>, String> {
    let Some(note) = note else { return Ok(None) };
    let note = note.trim();
    if note.is_empty() || note.chars().count() > 5000 {
        return Err("must be 1 to 5000 characters".to_owned());
    }
    Ok(Some(note.to_owned()))
}

/// Where to put the task among its siblings.
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct MoveTaskRequest {
    /// Place the task directly after this sibling (same parent, same group);
    /// `null` or omitted puts it first.
    #[serde(default)]
    pub after_id: Option<Uuid>,
}

/// `Some(None)` for a missing date, `None` (error recorded) for an invalid one.
fn optional_date(
    validator: &mut Validator,
    field: &'static str,
    raw: Option<&str>,
) -> Option<Option<Date>> {
    match raw {
        Some(raw) => validator.check(field, parse_date(raw)).map(Some),
        None => Some(None),
    }
}

/// Like [`optional_date`] for a PATCH field that may be absent or `null`.
fn nullable_date(
    validator: &mut Validator,
    field: &'static str,
    raw: Option<Option<String>>,
) -> Option<Option<Option<Date>>> {
    match raw {
        Some(raw) => optional_date(validator, field, raw.as_deref()).map(Some),
        None => Some(None),
    }
}
