//! Overview response bodies: progress, time, fields and sprint history.

use serde::Serialize;
use time::Date;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::{
    progress::ProgressResponse,
    reporting::model::{
        DropdownOptionCount, FieldSummaries, NumberFieldSummary, Overview, SprintHistory,
        TimeSummary, UserTime,
    },
    sprints::dto::SprintCompletionResponse,
    validation::day_text,
};

#[derive(Serialize, ToSchema)]
pub struct OverviewResponse {
    /// Non-archived tasks (subtasks included) and their points by category.
    pub progress: ProgressResponse,
    pub total_tasks: i64,
    /// Tasks without any assignee, subtasks included.
    pub unassigned_tasks: i64,
    pub time: TimeSummaryResponse,
    pub fields: FieldSummariesResponse,
    /// The 20 most recently completed sprints of the same group; empty for
    /// scopes other than a sprint overview.
    pub sprint_history: Vec<SprintHistoryResponse>,
}

#[derive(Serialize, ToSchema)]
pub struct TimeSummaryResponse {
    /// Sum of the tasks' own time estimates, in minutes.
    pub estimate_minutes: i64,
    /// Stopped time only, in whole seconds. Running timers add nothing.
    pub spent_seconds: i64,
    pub by_user: Vec<UserTimeResponse>,
}

#[derive(Serialize, ToSchema)]
pub struct UserTimeResponse {
    pub user_id: Uuid,
    pub user_name: String,
    pub seconds: i64,
}

impl From<UserTime> for UserTimeResponse {
    fn from(row: UserTime) -> Self {
        Self {
            user_id: row.user_id,
            user_name: row.user_name,
            seconds: row.seconds,
        }
    }
}

impl From<TimeSummary> for TimeSummaryResponse {
    fn from(summary: TimeSummary) -> Self {
        Self {
            estimate_minutes: summary.estimate_minutes,
            spent_seconds: summary.spent_seconds,
            by_user: summary.by_user.into_iter().map(Into::into).collect(),
        }
    }
}

#[derive(Serialize, ToSchema)]
pub struct FieldSummariesResponse {
    /// Number-field aggregates over leaf tasks only (see the module docs).
    pub numbers: Vec<NumberFieldSummaryResponse>,
    /// Dropdown option counts over the same tasks. Zero counts are included.
    pub dropdowns: Vec<DropdownOptionCountResponse>,
}

#[derive(Serialize, ToSchema)]
pub struct NumberFieldSummaryResponse {
    pub field_id: Uuid,
    pub name: String,
    pub value_count: i64,
    pub sum: f64,
    pub average: f64,
}

impl From<NumberFieldSummary> for NumberFieldSummaryResponse {
    fn from(row: NumberFieldSummary) -> Self {
        Self {
            field_id: row.field_id,
            name: row.name,
            value_count: row.value_count,
            sum: row.sum,
            average: row.average,
        }
    }
}

#[derive(Serialize, ToSchema)]
pub struct DropdownOptionCountResponse {
    pub field_id: Uuid,
    pub field_name: String,
    pub option_id: Uuid,
    pub option_name: String,
    pub count: i64,
}

impl From<DropdownOptionCount> for DropdownOptionCountResponse {
    fn from(row: DropdownOptionCount) -> Self {
        Self {
            field_id: row.field_id,
            field_name: row.field_name,
            option_id: row.option_id,
            option_name: row.option_name,
            count: row.count,
        }
    }
}

impl From<FieldSummaries> for FieldSummariesResponse {
    fn from(fields: FieldSummaries) -> Self {
        Self {
            numbers: fields.numbers.into_iter().map(Into::into).collect(),
            dropdowns: fields.dropdowns.into_iter().map(Into::into).collect(),
        }
    }
}

#[derive(Serialize, ToSchema)]
pub struct SprintHistoryResponse {
    pub id: Uuid,
    pub name: String,
    #[serde(with = "day_text")]
    #[schema(value_type = String, example = "2026-11-27")]
    pub end_date: Date,
    #[serde(with = "time::serde::rfc3339")]
    pub completed_at: time::OffsetDateTime,
    pub completion: SprintCompletionResponse,
}

impl From<SprintHistory> for SprintHistoryResponse {
    fn from(row: SprintHistory) -> Self {
        Self {
            id: row.id,
            name: row.name,
            end_date: row.end_date,
            completed_at: row.completed_at,
            completion: row.completion.into(),
        }
    }
}

impl From<Overview> for OverviewResponse {
    fn from(overview: Overview) -> Self {
        Self {
            progress: overview.progress.into(),
            total_tasks: overview.total_tasks,
            unassigned_tasks: overview.unassigned_tasks,
            time: overview.time.into(),
            fields: overview.fields.into(),
            sprint_history: overview
                .sprint_history
                .into_iter()
                .map(Into::into)
                .collect(),
        }
    }
}
