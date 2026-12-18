//! Filters of task lists. The sort orders are in `order`.

use time::Date;
use uuid::Uuid;

use super::{
    fields::value::FieldFilterValue,
    model::{TaskKind, TaskPriority},
    values::TaskSearch,
};

/// Which tasks to list by their parent.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParentFilter {
    /// Tasks and subtasks.
    Any,
    /// Only tasks without a parent.
    TopLevel,
    /// Only direct subtasks of this task.
    Of(Uuid),
    /// Every descendant of this task, at any depth.
    DescendantsOf(Uuid),
}

/// An inclusive date range; either end may be open.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct DateRange {
    pub from: Option<Date>,
    pub to: Option<Date>,
}

/// A calendar window; both ends inclusive.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DateWindow {
    pub from: Date,
    pub to: Date,
}

/// Only tasks with a value for a custom field, optionally an equal one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FieldFilter {
    pub field_id: Uuid,
    /// `None`: any value.
    pub value: Option<FieldFilterValue>,
}

/// A field filter as requested: its value can only be parsed once the
/// field (and so its kind) is loaded, which the service does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RequestedFieldFilter {
    pub field_id: Uuid,
    pub value: Option<String>,
}

/// Which tasks to list by their sprint.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SprintFilter {
    Any,
    /// Only tasks in no sprint (the group's backlog).
    Backlog,
    /// Only tasks in this sprint.
    Of(Uuid),
}

/// Validated filters of a task list. `None` means "any".
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskFilter {
    pub status_id: Option<Uuid>,
    pub assignee_id: Option<Uuid>,
    pub kind: Option<TaskKind>,
    pub priority: Option<TaskPriority>,
    pub tag_id: Option<Uuid>,
    pub start: DateRange,
    pub due: DateRange,
    /// Only tasks whose start–due span overlaps this window.
    pub window: Option<DateWindow>,
    pub parent: ParentFilter,
    pub sprint: SprintFilter,
    pub epic_id: Option<Uuid>,
    /// Only tasks whose title or key contains this (lowercase) text.
    pub search: Option<TaskSearch>,
    /// List archived tasks instead of active ones.
    pub archived: bool,
    pub field: Option<FieldFilter>,
}

impl TaskFilter {
    /// No filter: every active task.
    pub fn all() -> Self {
        Self {
            status_id: None,
            assignee_id: None,
            kind: None,
            priority: None,
            tag_id: None,
            start: DateRange::default(),
            due: DateRange::default(),
            window: None,
            parent: ParentFilter::Any,
            sprint: SprintFilter::Any,
            epic_id: None,
            search: None,
            archived: false,
            field: None,
        }
    }
}
