//! Planner rows.

use serde::{Deserialize, Serialize};
use time::Date;
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, ToSchema, sqlx::Type, PartialEq, Eq)]
#[sqlx(type_name = "workspaces.time_off_kind", rename_all = "snake_case")]
#[serde(rename_all = "snake_case")]
pub enum TimeOffKind {
    Vacation,
    Sick,
    Holiday,
    Other,
}

pub struct MemberRow {
    pub user_id: Uuid,
    pub display_name: String,
    pub weekly_capacity_minutes: i32,
    pub work_days: i16,
}

pub struct TimeOffRow {
    pub id: Uuid,
    pub user_id: Uuid,
    pub start_date: Date,
    pub end_date: Date,
    pub kind: TimeOffKind,
    pub note: Option<String>,
}

pub struct TaskRow {
    pub id: Uuid,
    pub key: String,
    pub title: String,
    pub workspace_id: Uuid,
    pub space_name: String,
    pub group_id: Uuid,
    pub list_name: String,
    pub status_name: String,
    pub status_color: String,
    pub status_category: String,
    pub priority: Option<String>,
    pub start_date: Option<Date>,
    pub due_date: Option<Date>,
    pub time_estimate_minutes: Option<i32>,
    pub story_points: Option<i32>,
    pub assignee_ids: Vec<Uuid>,
}
