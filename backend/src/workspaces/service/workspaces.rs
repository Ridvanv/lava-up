//! Creating, editing, archiving and restoring workspaces (admins only).

use serde_json::json;
use uuid::Uuid;

use super::{WorkspaceService, name_conflict};
use crate::{
    audit::{self, AuditAction, AuditContext, NewAuditEvent},
    error::{AppError, AppResult},
    workspaces::{
        model::Workspace,
        repository,
        values::{WorkspaceDescription, WorkspaceName},
    },
};

pub struct CreateWorkspace {
    pub name: WorkspaceName,
    pub description: Option<WorkspaceDescription>,
}

/// `None` leaves a field unchanged; `description: Some(None)` clears it.
pub struct UpdateWorkspace {
    pub name: Option<WorkspaceName>,
    pub description: Option<Option<WorkspaceDescription>>,
}

impl WorkspaceService {
    pub async fn create(
        &self,
        context: AuditContext,
        command: CreateWorkspace,
    ) -> AppResult<Workspace> {
        let mut transaction = self.db.begin().await?;
        let workspace = repository::insert(
            &mut *transaction,
            command.name.as_str(),
            command
                .description
                .as_ref()
                .map(WorkspaceDescription::as_str),
            context.actor_id,
        )
        .await
        .map_err(name_conflict)?;
        let event =
            NewAuditEvent::for_workspace(context, AuditAction::WorkspaceCreated, workspace.id)
                .with_details(json!({ "name": workspace.name }));
        audit::repository::record(&mut *transaction, &event).await?;
        transaction.commit().await?;

        tracing::info!(workspace_id = %workspace.id, actor_id = ?context.actor_id, "workspace created");
        Ok(workspace)
    }

    /// Archived workspaces must be restored before they can be edited.
    pub async fn update(
        &self,
        context: AuditContext,
        id: Uuid,
        command: UpdateWorkspace,
    ) -> AppResult<Workspace> {
        let mut transaction = self.db.begin().await?;
        let current = repository::find_for_update(&mut *transaction, id)
            .await?
            .ok_or(AppError::NotFound)?;
        if current.is_archived() {
            return Err(AppError::conflict(
                "Archived workspaces cannot be changed. Restore it first.",
            ));
        }

        let new_name = command.name.as_ref().map(WorkspaceName::as_str);
        let new_description = command
            .description
            .as_ref()
            .map(|description| description.as_ref().map(WorkspaceDescription::as_str));
        let name_changes = new_name.is_some_and(|name| name != current.name);
        let description_changes = new_description
            .is_some_and(|description| description != current.description.as_deref());
        if !name_changes && !description_changes {
            return Ok(current);
        }

        let workspace = repository::update(&mut *transaction, id, new_name, new_description)
            .await
            .map_err(name_conflict)?;
        let mut changes = serde_json::Map::new();
        if name_changes {
            changes.insert(
                "name".into(),
                json!({ "from": current.name, "to": workspace.name }),
            );
        }
        if description_changes {
            changes.insert("description".into(), json!(true));
        }
        let event = NewAuditEvent::for_workspace(context, AuditAction::WorkspaceUpdated, id)
            .with_details(json!({ "changed": changes }));
        audit::repository::record(&mut *transaction, &event).await?;
        transaction.commit().await?;
        Ok(workspace)
    }

    /// Hides the workspace from its members. Archiving twice changes nothing.
    pub async fn archive(&self, context: AuditContext, id: Uuid) -> AppResult<Workspace> {
        self.set_archived(context, id, true).await
    }

    /// Makes an archived workspace visible again. Fails with `409` if another
    /// active workspace has taken its name in the meantime.
    pub async fn restore(&self, context: AuditContext, id: Uuid) -> AppResult<Workspace> {
        self.set_archived(context, id, false).await
    }

    async fn set_archived(
        &self,
        context: AuditContext,
        id: Uuid,
        archived: bool,
    ) -> AppResult<Workspace> {
        let mut transaction = self.db.begin().await?;
        let current = repository::find_for_update(&mut *transaction, id)
            .await?
            .ok_or(AppError::NotFound)?;
        if current.is_archived() == archived {
            return Ok(current);
        }
        let workspace = repository::set_archived(&mut *transaction, id, archived)
            .await
            .map_err(name_conflict)?;
        let action = if archived {
            AuditAction::WorkspaceArchived
        } else {
            AuditAction::WorkspaceRestored
        };
        let event = NewAuditEvent::for_workspace(context, action, id);
        audit::repository::record(&mut *transaction, &event).await?;
        transaction.commit().await?;

        tracing::info!(workspace_id = %id, actor_id = ?context.actor_id, archived, "workspace archive state changed");
        Ok(workspace)
    }
}
