//! Small enforcement helpers used at service lock boundaries.

use sqlx::PgExecutor;
use uuid::Uuid;

use crate::{
    access::{model::FieldVisibility, permission, repository},
    error::{AppError, AppResult},
    workspaces::model::Viewer,
};

/// Applies the viewer's workspace cap to the permission their handler checked.
/// System actors and reads with no specific required permission are unchanged.
pub async fn require_workspace(
    executor: impl PgExecutor<'_>,
    viewer: Viewer,
    workspace_id: Uuid,
) -> AppResult<()> {
    if viewer.is_system() {
        return Ok(());
    }
    let Some(required) = viewer.required else {
        return Ok(());
    };
    let cap = repository::member_role(executor, workspace_id, viewer.user_id).await?;
    if permission::is_allowed(viewer.role, cap, required) {
        Ok(())
    } else {
        Err(AppError::Forbidden)
    }
}

/// A disabled feature is hidden as `404`.
pub async fn require_feature(
    executor: impl PgExecutor<'_>,
    workspace_id: Uuid,
    feature: crate::access::model::Feature,
) -> AppResult<()> {
    if repository::feature_enabled(executor, workspace_id, feature).await? {
        Ok(())
    } else {
        Err(AppError::NotFound)
    }
}

/// Whether manager-only custom fields are visible to this viewer in workspace.
pub async fn include_manager_fields(
    executor: impl PgExecutor<'_>,
    viewer: Viewer,
    workspace_id: Uuid,
) -> AppResult<bool> {
    if viewer.is_system() || viewer.role == crate::users::model::Role::Admin {
        return Ok(true);
    }
    let cap = repository::member_role(executor, workspace_id, viewer.user_id).await?;
    Ok(permission::can_see_field(cap, viewer.role, true))
}

/// Whether a field with this visibility is visible to the viewer.
pub async fn can_see_field(
    executor: impl PgExecutor<'_>,
    viewer: Viewer,
    workspace_id: Uuid,
    visibility: FieldVisibility,
) -> AppResult<bool> {
    if visibility == FieldVisibility::All || viewer.is_system() {
        return Ok(true);
    }
    include_manager_fields(executor, viewer, workspace_id).await
}
