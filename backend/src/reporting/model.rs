//! All numbers are derived from persisted rows: no counters are stored and no
//! client supplies a total. Field totals deliberately count only leaf tasks
//! (tasks without children); a parent's own value is excluded when it has
//! subtasks, so the same work is never counted twice.

use serde::Deserialize;
use time::{Date, OffsetDateTime};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::{
    progress::Progress,
    sprints::model::SprintCompletion,
    tasks::model::{Task, TaskKind},
};

/// Which set of tasks an overview covers. The kind is passed to SQL as text so
/// one query serves every scope; the id is always a UUID.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scope {
    Group(Uuid),
    Workspace(Uuid),
    Sprint(Uuid),
    Epic(Uuid),
}

impl Scope {
    pub fn kind(self) -> &'static str {
        match self {
            Self::Group(_) => "group",
            Self::Workspace(_) => "workspace",
            Self::Sprint(_) => "sprint",
            Self::Epic(_) => "epic",
        }
    }

    pub fn id(self) -> Uuid {
        match self {
            Self::Group(id) | Self::Workspace(id) | Self::Sprint(id) | Self::Epic(id) => id,
        }
    }
}

/// Extra narrowing of a scope. Each `None` means no restriction.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TaskFilters {
    pub sprint_id: Option<Uuid>,
    pub epic_id: Option<Uuid>,
    pub assignee_id: Option<Uuid>,
    pub tag_id: Option<Uuid>,
    pub kind: Option<TaskKind>,
}

/// The date board's filters. Unlike an overview it hides subtasks by default,
/// matching the status board's cards.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct BoardFilters {
    pub sprint_id: Option<Uuid>,
    pub epic_id: Option<Uuid>,
    pub assignee_id: Option<Uuid>,
    pub tag_id: Option<Uuid>,
    pub kind: Option<TaskKind>,
    pub include_subtasks: bool,
}

impl From<BoardFilters> for TaskFilters {
    fn from(filter: BoardFilters) -> Self {
        Self {
            sprint_id: filter.sprint_id,
            epic_id: filter.epic_id,
            assignee_id: filter.assignee_id,
            tag_id: filter.tag_id,
            kind: filter.kind,
        }
    }
}

/// A validated inclusive date range for the date board.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DateRange {
    pub from: Date,
    pub to: Date,
}

/// How due dates are grouped into board columns. Week starts on Monday in
/// PostgreSQL's `date_trunc`, which is the API's rule.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum DateBucketKind {
    Day,
    Week,
    Month,
}

impl DateBucketKind {
    pub fn sql_unit(self) -> &'static str {
        match self {
            Self::Day => "day",
            Self::Week => "week",
            Self::Month => "month",
        }
    }
}

/// One number custom field's aggregate over the leaf tasks in scope.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct NumberFieldSummary {
    pub field_id: Uuid,
    pub name: String,
    /// Tasks with a value of this field.
    pub value_count: i64,
    pub sum: f64,
    pub average: f64,
}

/// One dropdown option's count over the leaf tasks in scope.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct DropdownOptionCount {
    pub field_id: Uuid,
    pub field_name: String,
    pub option_id: Uuid,
    pub option_name: String,
    pub count: i64,
}

#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
pub struct FieldSummaries {
    pub numbers: Vec<NumberFieldSummary>,
    pub dropdowns: Vec<DropdownOptionCount>,
}

/// Time tracked against time estimated, with the tracked seconds per user.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TimeSummary {
    pub estimate_minutes: i64,
    pub spent_seconds: i64,
    pub by_user: Vec<UserTime>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UserTime {
    pub user_id: Uuid,
    pub user_name: String,
    pub seconds: i64,
}

/// A completed sprint's recorded results, for basic sprint history.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SprintHistory {
    pub id: Uuid,
    pub name: String,
    pub end_date: Date,
    pub completed_at: OffsetDateTime,
    pub completion: SprintCompletion,
}

/// Everything the reports show for one scope.
#[derive(Debug, Clone, PartialEq)]
pub struct Overview {
    pub progress: Progress,
    pub total_tasks: i64,
    pub unassigned_tasks: i64,
    pub time: TimeSummary,
    pub fields: FieldSummaries,
    /// Last 20 completed sprints, only for a sprint overview.
    pub sprint_history: Vec<SprintHistory>,
}

/// One generated due-date column. Empty columns have zero counts and no cards.
#[derive(Debug, Clone)]
pub struct DateBucket {
    pub start: Date,
    pub task_count: i64,
    pub points: i64,
    pub tasks: Vec<Task>,
}

#[derive(Debug, Clone)]
pub struct DateBoard {
    /// The workspace's IANA time zone, included so the client can label days.
    pub time_zone: String,
    pub buckets: Vec<DateBucket>,
}
