//! Bodies of the planning endpoints.

use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::{
    error::{AppError, AppResult},
    sprints::model::SprintStatus,
    tasks::{dto::TaskResponse, values::TaskSearch},
};

/// Narrows the planning's tasks.
#[derive(Deserialize, IntoParams)]
#[serde(deny_unknown_fields)]
#[into_params(parameter_in = Query)]
pub struct PlanningQuery {
    /// Only tasks whose title, key, sprint name or sprint project contains this text, ignoring
    /// case. Members are always all returned.
    pub q: Option<String>,
}

impl PlanningQuery {
    /// `None` for no (or blank) search; `422` if the text is too long.
    pub fn search(&self) -> AppResult<Option<TaskSearch>> {
        self.q
            .as_deref()
            .map_or(Ok(None), TaskSearch::parse)
            .map_err(|message| AppError::field("q", message))
    }
}

/// The workspace's planning list: its members' capacity and its top-level tasks.
#[derive(Serialize, ToSchema)]
pub struct PlanningResponse {
    pub workspace_id: Uuid,
    /// The group that holds the planning tasks (create tasks, statuses and fields through it).
    pub group_id: Uuid,
    pub name: String,
    /// Active workspace members, alphabetically, with their weekly capacity.
    pub members: Vec<PlanningMemberResponse>,
    /// Top-level tasks: planned months first (oldest first), then unplanned, in list order.
    pub items: Vec<PlanningItemResponse>,
}

#[derive(Serialize, ToSchema)]
pub struct PlanningMemberResponse {
    pub user_id: Uuid,
    pub display_name: String,
    /// Minutes of work per week, spread over `work_days`.
    pub weekly_capacity_minutes: i32,
    /// Bit 0 is Monday ... bit 6 is Sunday; 31 is Monday to Friday.
    pub work_days: i16,
}

#[derive(Serialize, ToSchema)]
pub struct PlanningItemResponse {
    pub task: TaskResponse,
    /// The first day of the month the task is planned in (`YYYY-MM-DD`), or `null`.
    #[schema(example = "2026-11-01")]
    pub planned_month: Option<String>,
    /// The time estimates of the task and all its subtasks, in minutes.
    pub estimate_minutes: i64,
    /// Time logged on the task and all its subtasks, plus on the tasks of its sprint, in
    /// seconds (running timers up to now).
    pub tracked_seconds: i64,
    /// The sprint this task stands for; `null` while the work is still in prep.
    pub sprint: Option<PlanningSprintResponse>,
}

/// A sprint behind a planning task, with the project (list) and space it is in.
#[derive(Serialize, ToSchema)]
pub struct PlanningSprintResponse {
    pub id: Uuid,
    pub name: String,
    pub status: SprintStatus,
    #[schema(example = "2026-11-02")]
    pub start_date: String,
    #[schema(example = "2026-11-13")]
    pub end_date: String,
    pub group_id: Uuid,
    pub group_name: String,
    pub workspace_id: Uuid,
    pub workspace_name: String,
}

/// Plans a prep task: creates its sprint (planned, not started) in a project (list).
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct PlanSprintRequest {
    /// The project (list) the sprint goes in.
    pub group_id: Uuid,
    /// Defaults to the task's title.
    #[schema(example = "Nederwoon Sprint 6")]
    pub name: Option<String>,
    /// The sprint goal; defaults to the task's description.
    pub goal: Option<String>,
    /// `YYYY-MM-DD`.
    #[schema(value_type = String, format = Date, example = "2026-12-07")]
    pub start_date: String,
    /// `YYYY-MM-DD`; on or after `start_date`.
    #[schema(value_type = String, format = Date, example = "2026-12-18")]
    pub end_date: String,
    /// An active member of the project.
    pub lead_id: Uuid,
}

/// A member's capacity in minutes per week.
#[derive(Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct CapacityBody {
    /// 0 (not plannable) to 10080 (a full week).
    #[schema(example = 2400)]
    pub weekly_capacity_minutes: i32,
}

impl CapacityBody {
    pub fn into_minutes(self) -> AppResult<i32> {
        if (0..=10_080).contains(&self.weekly_capacity_minutes) {
            Ok(self.weekly_capacity_minutes)
        } else {
            Err(AppError::field(
                "weekly_capacity_minutes",
                "must be from 0 to 10080 minutes",
            ))
        }
    }
}

/// The team space: the one space above all others, holding the company's planning and team docs.
#[derive(Serialize, ToSchema)]
pub struct TeamSpaceResponse {
    pub workspace_id: Uuid,
    pub name: String,
    pub planning_group_id: Option<Uuid>,
}

/// Creates the team space. Every user is added to it.
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct CreateTeamSpaceRequest {
    /// Defaults to "Team"; can be renamed later like any space.
    #[schema(example = "Lava Team")]
    pub name: Option<String>,
}
