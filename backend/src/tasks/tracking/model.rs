//! Time tracking domain types.

use time::{Date, OffsetDateTime};
use uuid::Uuid;

/// A time entry with its task and the user who logged it, built by SQL.
#[derive(Debug, Clone)]
pub struct TimeEntry {
    pub id: Uuid,
    pub task_id: Uuid,
    /// The task's key (`WEB-142`) and title, so the caller's own list is readable.
    pub task_key: String,
    pub task_title: String,
    pub user_id: Uuid,
    pub user_name: String,
    pub started_at: OffsetDateTime,
    /// `None` while the timer runs.
    pub ended_at: Option<OffsetDateTime>,
    pub note: Option<String>,
}

/// The fields a time entry is written with.
#[derive(Debug, Clone, Copy)]
pub struct EntryFields<'a> {
    pub started_at: OffsetDateTime,
    pub ended_at: Option<OffsetDateTime>,
    pub note: Option<&'a str>,
}

/// How totals are grouped: days, or weeks starting on Monday.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Period {
    Day,
    Week,
}

impl Period {
    /// The argument of `date_trunc`.
    pub fn unit(self) -> &'static str {
        match self {
            Self::Day => "day",
            Self::Week => "week",
        }
    }
}

/// Seconds of stopped entries in one day or week (`start` is the day, or the
/// Monday of the week), in the workspace time zone.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PeriodTotal {
    pub start: Date,
    pub seconds: i64,
}

/// Seconds one user logged.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UserTotal {
    pub user_id: Uuid,
    pub user_name: String,
    pub seconds: i64,
}

/// Seconds the caller logged on one task.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskTotal {
    pub task_id: Uuid,
    pub task_key: String,
    pub task_title: String,
    pub seconds: i64,
}

/// A task's estimate and the totals over its subtree (subtasks included).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskTimeSummary {
    /// The task's own estimate; `None` when it has none.
    pub estimate_minutes: Option<i32>,
    /// The estimates of the task and all its subtasks.
    pub total_estimate_minutes: i64,
    pub spent_seconds: i64,
    pub users: Vec<UserTotal>,
    pub days: Vec<PeriodTotal>,
    pub weeks: Vec<PeriodTotal>,
}

/// The caller's own totals over a date range, across the tasks they can see.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MyTotals {
    pub days: Vec<PeriodTotal>,
    pub weeks: Vec<PeriodTotal>,
    pub tasks: Vec<TaskTotal>,
}
