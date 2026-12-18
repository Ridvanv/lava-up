//! The workspace's story point scale: the values its tasks may be estimated
//! with. One scale per workspace (like ClickUp), so points compare across
//! its groups and sprints. Changing it never rewrites existing estimates.

use serde_json::json;
use uuid::Uuid;

use super::WorkspaceService;
use crate::{
    audit::{self, AuditAction, AuditContext, NewAuditEvent},
    error::{AppError, AppResult},
    workspaces::{model::Viewer, repository, values::PointScale},
};

impl WorkspaceService {
    /// The point values, ascending. `404` if the viewer cannot see the workspace.
    pub async fn point_scale(&self, viewer: Viewer, id: Uuid) -> AppResult<Vec<i32>> {
        self.get(viewer, id).await?;
        repository::point_scale(&self.db, id)
            .await?
            .ok_or(AppError::NotFound)
    }

    /// Replaces the scale (`workspaces.manage`). Tasks keep their estimates,
    /// even ones no longer on the scale; new estimates must be on it.
    pub async fn set_point_scale(
        &self,
        context: AuditContext,
        id: Uuid,
        scale: &PointScale,
    ) -> AppResult<Vec<i32>> {
        let mut transaction = self.db.begin().await?;
        let current = repository::find_for_update(&mut *transaction, id)
            .await?
            .ok_or(AppError::NotFound)?;
        if current.is_archived() {
            return Err(AppError::conflict(
                "Archived workspaces cannot be changed. Restore it first.",
            ));
        }
        let previous = repository::point_scale(&mut *transaction, id)
            .await?
            .ok_or(AppError::NotFound)?;
        if previous == scale.values() {
            return Ok(previous);
        }
        repository::set_point_scale(&mut *transaction, id, scale.values()).await?;
        let change = json!({ "point_scale": { "from": previous, "to": scale.values() } });
        let event = NewAuditEvent::for_workspace(context, AuditAction::WorkspaceUpdated, id)
            .with_details(json!({ "changed": change }));
        audit::repository::record(&mut *transaction, &event).await?;
        transaction.commit().await?;
        Ok(scale.values().to_vec())
    }
}
