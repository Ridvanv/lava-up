use serde_json::json;
use sqlx::PgPool;
use uuid::Uuid;

use super::{model::WorkspaceFolder, repository, values::FolderName};
use crate::{
    audit::{self, AuditAction, AuditContext, NewAuditEvent},
    error::{AppError, AppResult},
    workspaces::{self, model::Viewer},
};

pub struct CreateFolder {
    pub name: FolderName,
    pub position: i32,
}
pub struct UpdateFolder {
    pub name: Option<FolderName>,
    pub position: Option<i32>,
}

#[derive(Clone)]
pub struct FolderService {
    db: PgPool,
}

impl FolderService {
    pub fn new(db: PgPool) -> Self {
        Self { db }
    }

    pub async fn list(
        &self,
        viewer: Viewer,
        workspace_id: Uuid,
        archived: bool,
    ) -> AppResult<Vec<WorkspaceFolder>> {
        workspaces::repository::find_visible(
            &self.db,
            workspace_id,
            viewer.user_id,
            viewer.sees_all,
        )
        .await?
        .ok_or(AppError::NotFound)?;
        Ok(repository::list_visible(
            &self.db,
            workspace_id,
            viewer.user_id,
            viewer.sees_all,
            archived,
        )
        .await?)
    }

    pub async fn create(
        &self,
        viewer: Viewer,
        ctx: AuditContext,
        workspace_id: Uuid,
        cmd: CreateFolder,
    ) -> AppResult<WorkspaceFolder> {
        let mut tx = self.db.begin().await?;
        let ws = workspaces::repository::lock_visible_shared(
            &mut *tx,
            workspace_id,
            viewer.user_id,
            viewer.sees_all,
        )
        .await?
        .ok_or(AppError::NotFound)?;
        if ws.is_archived() {
            return Err(AppError::conflict(
                "Folders cannot be created in an archived workspace.",
            ));
        }
        let id = repository::insert(
            &mut *tx,
            workspace_id,
            cmd.name.as_str(),
            cmd.position,
            ctx.actor_id,
        )
        .await
        .map_err(repository::conflict)?;
        audit::repository::record(
            &mut *tx,
            &NewAuditEvent::for_workspace(ctx, AuditAction::WorkspaceFolderCreated, workspace_id)
                .with_details(json!({"folder_id": id, "name": cmd.name.as_str()})),
        )
        .await?;
        let folder = repository::find(&mut *tx, id)
            .await?
            .ok_or(AppError::NotFound)?;
        tx.commit().await?;
        Ok(folder)
    }

    pub async fn update(
        &self,
        viewer: Viewer,
        ctx: AuditContext,
        id: Uuid,
        cmd: UpdateFolder,
    ) -> AppResult<WorkspaceFolder> {
        let mut tx = self.db.begin().await?;
        let folder = lock_visible(&mut tx, viewer, id).await?;
        if folder.is_archived() {
            return Err(AppError::conflict("Archived folder cannot be changed."));
        }
        let name = cmd.name.as_ref().map(FolderName::as_str);
        let changed = name.is_some_and(|n| n != folder.name)
            || cmd.position.is_some_and(|p| p != folder.position);
        if !changed {
            return Ok(folder);
        }
        repository::update(&mut *tx, id, name, cmd.position)
            .await
            .map_err(repository::conflict)?;
        audit::repository::record(
            &mut *tx,
            &NewAuditEvent::for_workspace(
                ctx,
                AuditAction::WorkspaceFolderUpdated,
                folder.workspace_id,
            )
            .with_details(json!({"folder_id": id})),
        )
        .await?;
        let folder = repository::find(&mut *tx, id)
            .await?
            .ok_or(AppError::NotFound)?;
        tx.commit().await?;
        Ok(folder)
    }

    pub async fn set_archived(
        &self,
        viewer: Viewer,
        ctx: AuditContext,
        id: Uuid,
        archived: bool,
    ) -> AppResult<WorkspaceFolder> {
        let mut tx = self.db.begin().await?;
        let folder = lock_visible(&mut tx, viewer, id).await?;
        if folder.is_archived() == archived {
            return Ok(folder);
        }
        if archived && repository::has_active_groups(&mut *tx, id).await? {
            return Err(AppError::conflict(
                "Folder has active groups; move or archive them before archiving the folder.",
            ));
        }
        repository::set_archived(&mut *tx, id, archived)
            .await
            .map_err(repository::conflict)?;
        let action = if archived {
            AuditAction::WorkspaceFolderArchived
        } else {
            AuditAction::WorkspaceFolderRestored
        };
        audit::repository::record(
            &mut *tx,
            &NewAuditEvent::for_workspace(ctx, action, folder.workspace_id)
                .with_details(json!({"folder_id": id})),
        )
        .await?;
        let folder = repository::find(&mut *tx, id)
            .await?
            .ok_or(AppError::NotFound)?;
        tx.commit().await?;
        Ok(folder)
    }
}

async fn lock_visible(
    tx: &mut sqlx::PgConnection,
    viewer: Viewer,
    id: Uuid,
) -> AppResult<WorkspaceFolder> {
    let folder = repository::lock(&mut *tx, id)
        .await?
        .ok_or(AppError::NotFound)?;
    workspaces::repository::find_visible(
        &mut *tx,
        folder.workspace_id,
        viewer.user_id,
        viewer.sees_all,
    )
    .await?
    .ok_or(AppError::NotFound)?;
    crate::access::enforce::require_workspace(&mut *tx, viewer, folder.workspace_id).await?;
    Ok(folder)
}
