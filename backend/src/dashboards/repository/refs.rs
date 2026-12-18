//! Lookups that keep dashboard configurations inside their workspace and
//! reduce a workspace scope to the groups the viewer may actually see.

use sqlx::PgExecutor;
use uuid::Uuid;

/// Groups of a workspace that `viewer` may see. Admins see all, including
/// archived groups; everyone else only active groups they belong to.
pub async fn visible_groups(
    executor: impl PgExecutor<'_>,
    workspace_id: Uuid,
    user_id: Uuid,
    sees_all: bool,
) -> Result<Vec<Uuid>, sqlx::Error> {
    sqlx::query_file_scalar!(
        "queries/dashboards/refs/visible_groups.sql",
        workspace_id,
        user_id,
        sees_all,
    )
    .fetch_all(executor)
    .await
}

pub async fn group_in_workspace(
    executor: impl PgExecutor<'_>,
    id: Uuid,
    workspace_id: Uuid,
) -> Result<bool, sqlx::Error> {
    sqlx::query_file_scalar!(
        "queries/dashboards/refs/group_in_workspace.sql",
        id,
        workspace_id,
    )
    .fetch_one(executor)
    .await
    .map(|value| value.unwrap_or(false))
}

pub async fn sprint_in_workspace(
    executor: impl PgExecutor<'_>,
    id: Uuid,
    workspace_id: Uuid,
) -> Result<bool, sqlx::Error> {
    sqlx::query_file_scalar!(
        "queries/dashboards/refs/sprint_in_workspace.sql",
        id,
        workspace_id,
    )
    .fetch_one(executor)
    .await
    .map(|value| value.unwrap_or(false))
}

pub async fn epic_in_workspace(
    executor: impl PgExecutor<'_>,
    id: Uuid,
    workspace_id: Uuid,
) -> Result<bool, sqlx::Error> {
    sqlx::query_file_scalar!(
        "queries/dashboards/refs/epic_in_workspace.sql",
        id,
        workspace_id,
    )
    .fetch_one(executor)
    .await
    .map(|value| value.unwrap_or(false))
}

pub async fn task_in_workspace(
    executor: impl PgExecutor<'_>,
    id: Uuid,
    workspace_id: Uuid,
) -> Result<bool, sqlx::Error> {
    sqlx::query_file_scalar!(
        "queries/dashboards/refs/task_in_workspace.sql",
        id,
        workspace_id,
    )
    .fetch_one(executor)
    .await
    .map(|value| value.unwrap_or(false))
}

pub async fn status_in_workspace(
    executor: impl PgExecutor<'_>,
    id: Uuid,
    workspace_id: Uuid,
) -> Result<bool, sqlx::Error> {
    sqlx::query_file_scalar!(
        "queries/dashboards/refs/status_in_workspace.sql",
        id,
        workspace_id,
    )
    .fetch_one(executor)
    .await
    .map(|value| value.unwrap_or(false))
}

pub async fn tag_in_workspace(
    executor: impl PgExecutor<'_>,
    id: Uuid,
    workspace_id: Uuid,
) -> Result<bool, sqlx::Error> {
    sqlx::query_file_scalar!(
        "queries/dashboards/refs/tag_in_workspace.sql",
        id,
        workspace_id,
    )
    .fetch_one(executor)
    .await
    .map(|value| value.unwrap_or(false))
}

pub async fn user_in_workspace(
    executor: impl PgExecutor<'_>,
    id: Uuid,
    workspace_id: Uuid,
) -> Result<bool, sqlx::Error> {
    sqlx::query_file_scalar!(
        "queries/dashboards/refs/user_in_workspace.sql",
        id,
        workspace_id,
    )
    .fetch_one(executor)
    .await
    .map(|value| value.unwrap_or(false))
}

/// The active field's kind (`number` or `dropdown`) when it belongs to this
/// workspace. Archived fields are refused for new configurations.
pub async fn field_kind_in_workspace(
    executor: impl PgExecutor<'_>,
    id: Uuid,
    workspace_id: Uuid,
) -> Result<Option<String>, sqlx::Error> {
    sqlx::query_file_scalar!(
        "queries/dashboards/refs/field_kind_in_workspace.sql",
        id,
        workspace_id,
    )
    .fetch_optional(executor)
    .await
}

/// Whether a user belongs to a group. Used when an owner shares a dashboard
/// with a group; admins bypass this check in the service.
pub async fn group_has_member(
    executor: impl PgExecutor<'_>,
    group_id: Uuid,
    user_id: Uuid,
) -> Result<bool, sqlx::Error> {
    sqlx::query_file_scalar!(
        "queries/dashboards/refs/group_has_member.sql",
        group_id,
        user_id,
    )
    .fetch_one(executor)
    .await
    .map(|value| value.unwrap_or(false))
}
