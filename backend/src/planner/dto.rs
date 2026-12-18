//! Bodies of the planner endpoints.

use serde::{Deserialize, Serialize};
use time::Date;
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use super::model::{MemberRow, TaskRow, TimeOffKind, TimeOffRow};
use crate::{
    error::{AppError, AppResult},
    tasks::values::{format_date, parse_date},
};

#[derive(Deserialize, IntoParams)]
#[serde(deny_unknown_fields)]
#[into_params(parameter_in = Query)]
pub struct PlannerQuery {
    /// First day, `YYYY-MM-DD`.
    pub from: String,
    /// Last day, `YYYY-MM-DD`; at most 120 days after `from`.
    pub to: String,
    /// Also return open assigned tasks with no dates.
    #[serde(default)]
    pub unscheduled: bool,
}

impl PlannerQuery {
    pub fn range(&self) -> AppResult<(Date, Date)> {
        let from = parse_date(&self.from).map_err(|message| AppError::field("from", message))?;
        let to = parse_date(&self.to).map_err(|message| AppError::field("to", message))?;
        if to < from || (to - from).whole_days() > 120 {
            return Err(AppError::field("to", "must be 0 to 120 days after from"));
        }
        Ok((from, to))
    }
}

/// Everyone's capacity, availability and scheduled work for a date range.
#[derive(Serialize, ToSchema)]
pub struct PlannerResponse {
    /// The team space that stores capacity; `null` until it exists.
    pub team_workspace_id: Option<Uuid>,
    pub members: Vec<PlannerMemberResponse>,
    pub time_off: Vec<TimeOffResponse>,
    pub tasks: Vec<PlannerTaskResponse>,
}

#[derive(Serialize, ToSchema)]
pub struct PlannerMemberResponse {
    pub user_id: Uuid,
    pub display_name: String,
    /// Minutes of work per week, spread evenly over `work_days`.
    pub weekly_capacity_minutes: i32,
    /// Bit 0 is Monday ... bit 6 is Sunday; 31 is Monday to Friday.
    pub work_days: i16,
}

impl From<MemberRow> for PlannerMemberResponse {
    fn from(row: MemberRow) -> Self {
        Self {
            user_id: row.user_id,
            display_name: row.display_name,
            weekly_capacity_minutes: row.weekly_capacity_minutes,
            work_days: row.work_days,
        }
    }
}

#[derive(Serialize, ToSchema)]
pub struct TimeOffResponse {
    pub id: Uuid,
    pub user_id: Uuid,
    #[schema(example = "2026-12-21")]
    pub start_date: String,
    #[schema(example = "2026-12-24")]
    pub end_date: String,
    pub kind: TimeOffKind,
    pub note: Option<String>,
}

impl From<TimeOffRow> for TimeOffResponse {
    fn from(row: TimeOffRow) -> Self {
        Self {
            id: row.id,
            user_id: row.user_id,
            start_date: format_date(row.start_date),
            end_date: format_date(row.end_date),
            kind: row.kind,
            note: row.note,
        }
    }
}

#[derive(Serialize, ToSchema)]
pub struct PlannerTaskResponse {
    pub id: Uuid,
    pub key: String,
    pub title: String,
    pub workspace_id: Uuid,
    pub space_name: String,
    pub group_id: Uuid,
    pub list_name: String,
    pub status_name: String,
    pub status_color: String,
    /// `not_started`, `active`, `completed` or `cancelled`.
    pub status_category: String,
    pub priority: Option<String>,
    pub start_date: Option<String>,
    pub due_date: Option<String>,
    pub time_estimate_minutes: Option<i32>,
    pub story_points: Option<i32>,
    pub assignee_ids: Vec<Uuid>,
}

impl From<TaskRow> for PlannerTaskResponse {
    fn from(row: TaskRow) -> Self {
        Self {
            id: row.id,
            key: row.key,
            title: row.title,
            workspace_id: row.workspace_id,
            space_name: row.space_name,
            group_id: row.group_id,
            list_name: row.list_name,
            status_name: row.status_name,
            status_color: row.status_color,
            status_category: row.status_category,
            priority: row.priority,
            start_date: row.start_date.map(format_date),
            due_date: row.due_date.map(format_date),
            time_estimate_minutes: row.time_estimate_minutes,
            story_points: row.story_points,
            assignee_ids: row.assignee_ids,
        }
    }
}

/// Someone's capacity: how much they work per week, and on which days.
#[derive(Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct PlannerCapacityBody {
    /// 0 (not plannable) to 10080.
    #[schema(example = 2400)]
    pub weekly_capacity_minutes: i32,
    /// Bit 0 is Monday ... bit 6 is Sunday; 31 is Monday to Friday.
    #[schema(example = 31)]
    pub work_days: i16,
}

impl PlannerCapacityBody {
    pub fn validate(&self) -> AppResult<()> {
        if !(0..=10_080).contains(&self.weekly_capacity_minutes) {
            return Err(AppError::field(
                "weekly_capacity_minutes",
                "must be from 0 to 10080 minutes",
            ));
        }
        if !(0..=127).contains(&self.work_days) {
            return Err(AppError::field(
                "work_days",
                "must be a weekday mask from 0 to 127",
            ));
        }
        Ok(())
    }
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct CreateTimeOffRequest {
    /// Defaults to yourself; someone else needs `workspaces.manage`.
    pub user_id: Option<Uuid>,
    #[schema(example = "2026-12-21")]
    pub start_date: String,
    #[schema(example = "2026-12-24")]
    pub end_date: String,
    #[serde(default = "vacation")]
    pub kind: TimeOffKind,
    pub note: Option<String>,
}

fn vacation() -> TimeOffKind {
    TimeOffKind::Vacation
}

impl CreateTimeOffRequest {
    pub fn dates(&self) -> AppResult<(Date, Date)> {
        let start = parse_date(&self.start_date)
            .map_err(|message| AppError::field("start_date", message))?;
        let end =
            parse_date(&self.end_date).map_err(|message| AppError::field("end_date", message))?;
        if end < start || (end - start).whole_days() > 366 {
            return Err(AppError::field(
                "end_date",
                "must be 0 to 366 days after start_date",
            ));
        }
        Ok((start, end))
    }

    pub fn note(&self) -> AppResult<Option<String>> {
        let note = self
            .note
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty());
        if note.is_some_and(|value| value.chars().count() > 200) {
            return Err(AppError::field("note", "must be at most 200 characters"));
        }
        Ok(note.map(str::to_owned))
    }
}
