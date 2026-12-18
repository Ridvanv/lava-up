//! Response bodies for time tracking.

use serde::Serialize;
use time::{Date, OffsetDateTime};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::tasks::tracking::model::{
    MyTotals, PeriodTotal, TaskTimeSummary, TaskTotal, TimeEntry, UserTotal,
};

#[derive(Serialize, ToSchema)]
pub struct TimeEntryResponse {
    pub id: Uuid,
    pub task_id: Uuid,
    /// The task's key, e.g. `WEB-142`.
    pub task_key: String,
    pub task_title: String,
    pub user_id: Uuid,
    pub user_name: String,
    #[serde(with = "time::serde::rfc3339")]
    pub started_at: OffsetDateTime,
    /// `null` while the timer runs.
    #[serde(with = "time::serde::rfc3339::option")]
    pub ended_at: Option<OffsetDateTime>,
    /// Whole seconds; `null` while the timer runs.
    pub duration_seconds: Option<i64>,
    pub note: Option<String>,
}

impl From<TimeEntry> for TimeEntryResponse {
    fn from(entry: TimeEntry) -> Self {
        Self {
            duration_seconds: entry
                .ended_at
                .map(|ended_at| (ended_at - entry.started_at).whole_seconds()),
            id: entry.id,
            task_id: entry.task_id,
            task_key: entry.task_key,
            task_title: entry.task_title,
            user_id: entry.user_id,
            user_name: entry.user_name,
            started_at: entry.started_at,
            ended_at: entry.ended_at,
            note: entry.note,
        }
    }
}

/// Seconds in one day or week. `start` is the day, or the Monday of the week.
#[derive(Serialize, ToSchema)]
pub struct PeriodResponse {
    #[serde(with = "crate::validation::day_text")]
    #[schema(value_type = String, example = "2026-11-02")]
    pub start: Date,
    pub seconds: i64,
}

impl From<PeriodTotal> for PeriodResponse {
    fn from(total: PeriodTotal) -> Self {
        Self {
            start: total.start,
            seconds: total.seconds,
        }
    }
}

#[derive(Serialize, ToSchema)]
pub struct UserTimeResponse {
    pub user_id: Uuid,
    pub user_name: String,
    pub seconds: i64,
}

impl From<UserTotal> for UserTimeResponse {
    fn from(total: UserTotal) -> Self {
        Self {
            user_id: total.user_id,
            user_name: total.user_name,
            seconds: total.seconds,
        }
    }
}

/// A task's estimate and its totals, subtasks included.
#[derive(Serialize, ToSchema)]
pub struct TaskTimeResponse {
    /// The task's own estimate in minutes; `null` when it has none.
    pub estimate_minutes: Option<i32>,
    /// The estimates of the task and all its subtasks, in minutes.
    pub total_estimate_minutes: i64,
    /// Stopped time on the task and its subtasks, in whole seconds.
    pub spent_seconds: i64,
    pub users: Vec<UserTimeResponse>,
    pub days: Vec<PeriodResponse>,
    pub weeks: Vec<PeriodResponse>,
}

impl From<TaskTimeSummary> for TaskTimeResponse {
    fn from(summary: TaskTimeSummary) -> Self {
        Self {
            estimate_minutes: summary.estimate_minutes,
            total_estimate_minutes: summary.total_estimate_minutes,
            spent_seconds: summary.spent_seconds,
            users: summary.users.into_iter().map(Into::into).collect(),
            days: summary.days.into_iter().map(Into::into).collect(),
            weeks: summary.weeks.into_iter().map(Into::into).collect(),
        }
    }
}

#[derive(Serialize, ToSchema)]
pub struct TaskTotalResponse {
    pub task_id: Uuid,
    pub task_key: String,
    pub task_title: String,
    pub seconds: i64,
}

impl From<TaskTotal> for TaskTotalResponse {
    fn from(total: TaskTotal) -> Self {
        Self {
            task_id: total.task_id,
            task_key: total.task_key,
            task_title: total.task_title,
            seconds: total.seconds,
        }
    }
}

/// The caller's own totals over a date range.
#[derive(Serialize, ToSchema)]
pub struct MyTotalsResponse {
    pub days: Vec<PeriodResponse>,
    pub weeks: Vec<PeriodResponse>,
    pub tasks: Vec<TaskTotalResponse>,
}

impl From<MyTotals> for MyTotalsResponse {
    fn from(totals: MyTotals) -> Self {
        Self {
            days: totals.days.into_iter().map(Into::into).collect(),
            weeks: totals.weeks.into_iter().map(Into::into).collect(),
            tasks: totals.tasks.into_iter().map(Into::into).collect(),
        }
    }
}
