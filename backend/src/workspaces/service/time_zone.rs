//! The workspace's time zone: the zone its days are counted in (time totals
//! and date filters). Changing it changes how later reads group days; stored
//! time entries are unchanged.

use serde_json::json;
use uuid::Uuid;

use super::WorkspaceService;
use crate::{
    audit::{self, AuditAction, AuditContext, NewAuditEvent},
    error::{AppError, AppResult},
    workspaces::{model::Viewer, repository, values::TimeZoneName},
};

impl WorkspaceService {
    /// The time zone name. `404` if the viewer cannot see the workspace.
    pub async fn time_zone(&self, viewer: Viewer, id: Uuid) -> AppResult<String> {
        self.get(viewer, id).await?;
        repository::time_zone::time_zone(&self.db, id)
            .await?
            .ok_or(AppError::NotFound)
    }

    /// Replaces the time zone (`workspaces.manage`). `422` if PostgreSQL does
    /// not know the zone name; `409` if the workspace is archived.
    pub async fn set_time_zone(
        &self,
        context: AuditContext,
        id: Uuid,
        zone: &TimeZoneName,
    ) -> AppResult<String> {
        if !repository::time_zone::is_known(&self.db, zone.as_str()).await? {
            return Err(AppError::field(
                "time_zone",
                "must be an IANA time zone name, such as Europe/Berlin",
            ));
        }
        let mut transaction = self.db.begin().await?;
        let current = repository::find_for_update(&mut *transaction, id)
            .await?
            .ok_or(AppError::NotFound)?;
        if current.is_archived() {
            return Err(AppError::conflict(
                "Archived workspaces cannot be changed. Restore it first.",
            ));
        }
        let previous = repository::time_zone::time_zone(&mut *transaction, id)
            .await?
            .ok_or(AppError::NotFound)?;
        if previous == zone.as_str() {
            return Ok(previous);
        }
        repository::time_zone::set_time_zone(&mut *transaction, id, zone.as_str()).await?;
        let change = json!({ "time_zone": { "from": previous, "to": zone.as_str() } });
        let event = NewAuditEvent::for_workspace(context, AuditAction::WorkspaceUpdated, id)
            .with_details(json!({ "changed": change }));
        audit::repository::record(&mut *transaction, &event).await?;
        transaction.commit().await?;
        Ok(zone.as_str().to_owned())
    }
}
