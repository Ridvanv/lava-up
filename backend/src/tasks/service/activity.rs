//! The activity entries a task edit records.

use serde_json::{Value, json};
use time::Date;
use uuid::Uuid;

use crate::tasks::{
    model::{ActivityKind, NewActivity, Task, TaskPriority},
    repository::FieldChanges,
    values::format_date,
};

/// The activity entries for a change (title, description, status, priority,
/// estimate, dates, parent). A description change records no text, only
/// that it changed (descriptions can be long).
pub(super) fn activity_of(
    current: &Task,
    changes: &FieldChanges<'_>,
    new_parent: Option<Option<Uuid>>,
) -> Vec<NewActivity> {
    let change =
        |kind, from: Value, to: Value| NewActivity::new(kind, json!({ "from": from, "to": to }));
    let date = |date: Option<Date>| json!(date.map(format_date));
    let priority = |priority: Option<TaskPriority>| json!(priority.map(TaskPriority::as_str));
    let mut entries = Vec::new();
    if let Some(title) = changes.title {
        entries.push(change(
            ActivityKind::TitleChanged,
            json!(current.title),
            json!(title),
        ));
    }
    if changes.description.is_some() {
        entries.push(NewActivity::new(
            ActivityKind::DescriptionChanged,
            json!({}),
        ));
    }
    if let Some(status_id) = changes.status_id {
        entries.push(change(
            ActivityKind::StatusChanged,
            json!(current.status_id),
            json!(status_id),
        ));
    }
    if let Some(new) = changes.priority {
        let (from, to) = (priority(current.priority), priority(new));
        entries.push(change(ActivityKind::PriorityChanged, from, to));
    }
    if let Some(new) = changes.story_points {
        let (from, to) = (json!(current.story_points), json!(new));
        entries.push(change(ActivityKind::StoryPointsChanged, from, to));
    }
    if let Some(new) = changes.start_date {
        let (from, to) = (date(current.start_date), date(new));
        entries.push(change(ActivityKind::StartDateChanged, from, to));
    }
    if let Some(new) = changes.due_date {
        let (from, to) = (date(current.due_date), date(new));
        entries.push(change(ActivityKind::DueDateChanged, from, to));
    }
    if let Some(parent) = new_parent {
        let (from, to) = (json!(current.parent_task_id), json!(parent));
        entries.push(change(ActivityKind::ParentChanged, from, to));
    }
    entries
}
