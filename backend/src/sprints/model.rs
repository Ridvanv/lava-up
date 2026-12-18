//! Sprint domain types.

use serde::{Deserialize, Serialize};
use sqlx::types::Json;
use time::{Date, OffsetDateTime};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::progress::Progress;

/// Where a sprint is in its life: `planned` → `active` → `completed`, never
/// backwards. Several sprints of a group may be active at once. Stored as
/// the `sprint_status` Postgres enum.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema, sqlx::Type)]
#[sqlx(type_name = "tasks.sprint_status", rename_all = "snake_case")]
#[serde(rename_all = "snake_case")]
pub enum SprintStatus {
    Planned,
    Active,
    Completed,
}

impl SprintStatus {
    /// Planned and active sprints can still take tasks.
    pub fn is_open(self) -> bool {
        matches!(self, Self::Planned | Self::Active)
    }
}

/// A time box of a group's work.
#[derive(Debug, Clone)]
pub struct Sprint {
    pub id: Uuid,
    pub group_id: Uuid,
    pub name: String,
    /// Markdown.
    pub goal: Option<String>,
    pub start_date: Date,
    /// On or after `start_date` (database check).
    pub end_date: Date,
    pub status: SprintStatus,
    /// `None` only after the lead left the group.
    pub lead: Option<Json<SprintLead>>,
    pub created_by: Option<Uuid>,
    pub started_at: Option<OffsetDateTime>,
    pub completed_at: Option<OffsetDateTime>,
    pub created_at: OffsetDateTime,
    pub updated_at: OffsetDateTime,
    /// Its non-archived tasks and points per status category, now.
    pub progress: Json<Progress>,
    /// What it achieved, recorded when it was completed.
    pub completion: Option<Json<SprintCompletion>>,
    /// Set when its story points are hidden from some people.
    pub point_lock: Option<Json<PointLock>>,
}

/// A completed sprint's results, recorded at completion (its unfinished
/// tasks leave then). Counts cover every non-archived task, subtasks
/// included; completed, cancelled and moved never overlap (a finished subtask
/// of a moved task moves with it and counts as moved).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub struct SprintCompletion {
    pub total_tasks: i64,
    pub completed_tasks: i64,
    pub cancelled_tasks: i64,
    /// Estimated points of all its tasks.
    pub total_points: i64,
    pub completed_points: i64,
    /// Unfinished work that left the sprint.
    pub moved_tasks: i64,
    pub moved_points: i64,
    /// Where it went; `None` is the backlog.
    pub moved_to_sprint_id: Option<Uuid>,
}

/// The sprint lead, built by SQL with the sprint.
#[derive(Debug, Clone, Deserialize)]
pub struct SprintLead {
    pub user_id: Uuid,
    pub display_name: String,
}

/// Who hid the sprint's story points, and from whom. Built by SQL with the sprint.
#[derive(Debug, Clone, Deserialize)]
pub struct PointLock {
    /// The only person who can change or remove the lock.
    pub locked_by: Uuid,
    pub locked_by_name: String,
    pub hidden_from: Vec<Uuid>,
}

impl PointLock {
    /// Whether the points are hidden from this user.
    pub fn hides_from(&self, user_id: Uuid) -> bool {
        self.hidden_from.contains(&user_id)
    }
}
