//! Response bodies for the sprints API.

use serde::Serialize;
use time::OffsetDateTime;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::{
    progress::ProgressResponse,
    sprints::model::{Sprint, SprintCompletion, SprintStatus},
    tasks::values::format_date,
};

#[derive(Serialize, ToSchema)]
pub struct SprintResponse {
    pub id: Uuid,
    pub group_id: Uuid,
    pub name: String,
    /// Markdown.
    pub goal: Option<String>,
    /// `YYYY-MM-DD`.
    #[schema(format = Date, example = "2026-11-23")]
    pub start_date: String,
    /// `YYYY-MM-DD`, on or after `start_date`.
    #[schema(format = Date, example = "2026-12-04")]
    pub end_date: String,
    pub status: SprintStatus,
    /// `null` only if the lead has left the group; set a new one with PATCH.
    pub lead: Option<SprintLeadResponse>,
    pub created_by: Option<Uuid>,
    /// When the sprint was started (set for `active` and `completed`).
    #[serde(with = "time::serde::rfc3339::option")]
    pub started_at: Option<OffsetDateTime>,
    /// When the sprint was completed (set for `completed`).
    #[serde(with = "time::serde::rfc3339::option")]
    pub completed_at: Option<OffsetDateTime>,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339")]
    pub updated_at: OffsetDateTime,
    /// Its non-archived tasks (subtasks included) and points now. After
    /// completion only the finished work stays; see `completion`.
    pub progress: ProgressResponse,
    /// Set once completed: what the sprint achieved at that moment.
    pub completion: Option<SprintCompletionResponse>,
    /// Set when the story points are hidden from some people: the points
    /// column still shows for them, its values do not. Only `locked_by` can
    /// change or remove it.
    pub point_lock: Option<PointLockResponse>,
}

/// A space backlog's lock; `null` when everyone sees its points.
#[derive(Serialize, ToSchema)]
pub struct BacklogPointLockResponse {
    pub point_lock: Option<PointLockResponse>,
}

impl From<Option<crate::sprints::model::PointLock>> for BacklogPointLockResponse {
    fn from(lock: Option<crate::sprints::model::PointLock>) -> Self {
        Self {
            point_lock: lock.map(PointLockResponse::from),
        }
    }
}

impl From<crate::sprints::model::PointLock> for PointLockResponse {
    fn from(lock: crate::sprints::model::PointLock) -> Self {
        Self {
            locked_by: lock.locked_by,
            locked_by_name: lock.locked_by_name,
            hidden_from: lock.hidden_from,
        }
    }
}

/// Who hid the story points, and from whom.
#[derive(Serialize, ToSchema)]
pub struct PointLockResponse {
    pub locked_by: Uuid,
    pub locked_by_name: String,
    /// The people who do not see the points.
    pub hidden_from: Vec<Uuid>,
}

/// A completed sprint's results, recorded at completion. Counts cover every
/// non-archived task of the sprint, subtasks included. Completed, cancelled
/// and moved never overlap: a finished subtask of an unfinished task moves
/// with its parent and counts as moved.
#[derive(Serialize, ToSchema)]
pub struct SprintCompletionResponse {
    pub total_tasks: i64,
    /// Completed tasks that stayed in the sprint.
    pub completed_tasks: i64,
    /// Cancelled tasks that stayed in the sprint.
    pub cancelled_tasks: i64,
    /// Estimated points of all its tasks.
    pub total_points: i64,
    /// Points of the completed tasks that stayed.
    pub completed_points: i64,
    /// Unfinished tasks that left the sprint, with their points.
    pub moved_tasks: i64,
    pub moved_points: i64,
    /// Where they went; `null` is the backlog.
    pub moved_to_sprint_id: Option<Uuid>,
}

#[derive(Serialize, ToSchema)]
pub struct SprintLeadResponse {
    pub user_id: Uuid,
    pub display_name: String,
}

impl From<Sprint> for SprintResponse {
    fn from(sprint: Sprint) -> Self {
        Self {
            id: sprint.id,
            group_id: sprint.group_id,
            name: sprint.name,
            goal: sprint.goal,
            start_date: format_date(sprint.start_date),
            end_date: format_date(sprint.end_date),
            status: sprint.status,
            lead: sprint.lead.map(|lead| {
                let lead = lead.0;
                SprintLeadResponse {
                    user_id: lead.user_id,
                    display_name: lead.display_name,
                }
            }),
            created_by: sprint.created_by,
            started_at: sprint.started_at,
            completed_at: sprint.completed_at,
            created_at: sprint.created_at,
            updated_at: sprint.updated_at,
            progress: sprint.progress.0.into(),
            completion: sprint.completion.map(|completion| {
                let completion = completion.0;
                SprintCompletionResponse {
                    total_tasks: completion.total_tasks,
                    completed_tasks: completion.completed_tasks,
                    cancelled_tasks: completion.cancelled_tasks,
                    total_points: completion.total_points,
                    completed_points: completion.completed_points,
                    moved_tasks: completion.moved_tasks,
                    moved_points: completion.moved_points,
                    moved_to_sprint_id: completion.moved_to_sprint_id,
                }
            }),
            point_lock: sprint.point_lock.map(|lock| lock.0.into()),
        }
    }
}

impl From<SprintCompletion> for SprintCompletionResponse {
    fn from(completion: SprintCompletion) -> Self {
        Self {
            total_tasks: completion.total_tasks,
            completed_tasks: completion.completed_tasks,
            cancelled_tasks: completion.cancelled_tasks,
            total_points: completion.total_points,
            completed_points: completion.completed_points,
            moved_tasks: completion.moved_tasks,
            moved_points: completion.moved_points,
            moved_to_sprint_id: completion.moved_to_sprint_id,
        }
    }
}
