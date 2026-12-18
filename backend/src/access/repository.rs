//! Postgres is the source of truth for caps, gates and field
//! visibility; no session cache is involved, so changes apply immediately.

use sqlx::PgExecutor;
use uuid::Uuid;

use super::model::{Feature, FeatureState, FieldVisibility, FieldVisibilityEntry, WorkspaceRole};

/// The caller's cap in a workspace, or `None` for a non-member.
pub async fn member_role(
    executor: impl PgExecutor<'_>,
    workspace_id: Uuid,
    user_id: Uuid,
) -> Result<Option<WorkspaceRole>, sqlx::Error> {
    sqlx::query_file_scalar!("queries/access/member_role.sql", workspace_id, user_id,)
        .fetch_optional(executor)
        .await
}

/// Changes the cap for an existing member. Returns `false` if they are not one.
pub async fn set_member_role(
    executor: impl PgExecutor<'_>,
    workspace_id: Uuid,
    user_id: Uuid,
    role: WorkspaceRole,
) -> Result<bool, sqlx::Error> {
    let result = sqlx::query_file!(
        "queries/access/set_member_role.sql",
        workspace_id,
        user_id,
        role as WorkspaceRole,
    )
    .execute(executor)
    .await?;
    Ok(result.rows_affected() == 1)
}

/// Workspaces in the access contract: everything for an admin, otherwise the
/// caller's non-archived memberships.
pub async fn visible_workspaces(
    executor: impl PgExecutor<'_>,
    user_id: Uuid,
    sees_all: bool,
) -> Result<Vec<(Uuid, String, WorkspaceRole)>, sqlx::Error> {
    sqlx::query_file_as!(
        WorkspaceRow,
        "queries/access/visible_workspaces.sql",
        user_id,
        sees_all,
    )
    .fetch_all(executor)
    .await
    .map(|rows| {
        rows.into_iter()
            .map(|row| (row.id, row.name, row.workspace_role))
            .collect()
    })
}

struct WorkspaceRow {
    id: Uuid,
    name: String,
    workspace_role: WorkspaceRole,
}

/// Every gate with its effective state. A missing row means enabled.
pub async fn feature_states(
    executor: impl PgExecutor<'_>,
    workspace_id: Uuid,
) -> Result<Vec<FeatureState>, sqlx::Error> {
    sqlx::query_file_as!(
        FeatureState,
        "queries/access/feature_states.sql",
        workspace_id,
    )
    .fetch_all(executor)
    .await
}

pub async fn feature_enabled(
    executor: impl PgExecutor<'_>,
    workspace_id: Uuid,
    feature: Feature,
) -> Result<bool, sqlx::Error> {
    sqlx::query_file_scalar!(
        "queries/access/feature_enabled.sql",
        workspace_id,
        feature as Feature,
    )
    .fetch_one(executor)
    .await
}

pub async fn set_feature(
    executor: impl PgExecutor<'_>,
    workspace_id: Uuid,
    feature: Feature,
    enabled: bool,
) -> Result<(), sqlx::Error> {
    sqlx::query_file!(
        "queries/access/set_feature.sql",
        workspace_id,
        feature as Feature,
        enabled,
    )
    .execute(executor)
    .await?;
    Ok(())
}

/// Field ids a caller may see. `manager_only` hides `manager` fields.
pub async fn visible_field_ids(
    executor: impl PgExecutor<'_>,
    workspace_id: Uuid,
    include_manager: bool,
) -> Result<Vec<Uuid>, sqlx::Error> {
    sqlx::query_file_scalar!(
        "queries/access/visible_field_ids.sql",
        workspace_id,
        include_manager,
    )
    .fetch_all(executor)
    .await
}

/// All non-archived fields of a workspace, for the visibility management view.
pub async fn field_entries(
    executor: impl PgExecutor<'_>,
    workspace_id: Uuid,
) -> Result<Vec<FieldVisibilityEntry>, sqlx::Error> {
    sqlx::query_file_as!(
        FieldVisibilityEntry,
        "queries/access/field_entries.sql",
        workspace_id,
    )
    .fetch_all(executor)
    .await
}

/// The workspace that owns a field, used to keep cross-workspace writes out.
pub async fn field_workspace(
    executor: impl PgExecutor<'_>,
    field_id: Uuid,
) -> Result<Option<Uuid>, sqlx::Error> {
    sqlx::query_file_scalar!("queries/access/field_workspace.sql", field_id,)
        .fetch_optional(executor)
        .await
}

pub async fn set_field_visibility(
    executor: impl PgExecutor<'_>,
    field_id: Uuid,
    visibility: FieldVisibility,
) -> Result<bool, sqlx::Error> {
    let result = sqlx::query_file!(
        "queries/access/set_field_visibility.sql",
        field_id,
        visibility as FieldVisibility,
    )
    .execute(executor)
    .await?;
    Ok(result.rows_affected() == 1)
}
