use uuid::Uuid;

use super::TodoListService;
use crate::{
    audit::{self, AuditAction, AuditContext, NewAuditEvent},
    error::{AppError, AppResult},
    todo_lists::{dto, model::TodoList, repository},
    workspaces::{self, model::Viewer},
};

impl TodoListService {
    pub async fn list(
        &self,
        viewer: Viewer,
        workspace_id: Uuid,
        archived: bool,
    ) -> AppResult<Vec<TodoList>> {
        workspaces::repository::find_visible(
            &self.db,
            workspace_id,
            viewer.user_id,
            viewer.sees_all,
        )
        .await?
        .ok_or(AppError::NotFound)?;
        Ok(repository::list_lists(&self.db, workspace_id, archived).await?)
    }

    pub async fn create(
        &self,
        viewer: Viewer,
        ctx: AuditContext,
        workspace_id: Uuid,
        name: String,
        description: Option<String>,
    ) -> AppResult<TodoList> {
        let name = dto::clean_name(&name)?;
        let description = dto::clean_description(description)?;
        let mut tx = self.db.begin().await?;
        workspaces::repository::lock_visible_shared(
            &mut *tx,
            workspace_id,
            viewer.user_id,
            viewer.sees_all,
        )
        .await?
        .ok_or(AppError::NotFound)?;
        crate::access::enforce::require_workspace(&mut *tx, viewer, workspace_id).await?;
        if repository::count_lists(&mut *tx, workspace_id).await? >= 100 {
            return Err(AppError::conflict(
                "A workspace can have at most 100 active todo lists.",
            ));
        }
        let list = repository::insert_list(
            &mut *tx,
            Uuid::now_v7(),
            workspace_id,
            &name,
            description.as_deref(),
            ctx.actor_id,
        )
        .await?;
        audit::repository::record(
            &mut *tx,
            &NewAuditEvent::for_workspace(ctx, AuditAction::TodoListCreated, workspace_id)
                .with_details(serde_json::json!({"todo_list_id":list.id})),
        )
        .await?;
        tx.commit().await?;
        Ok(list)
    }

    pub async fn get(&self, viewer: Viewer, id: Uuid) -> AppResult<TodoList> {
        let list = repository::find_list(&self.db, id)
            .await?
            .ok_or(AppError::NotFound)?;
        workspaces::repository::find_visible(
            &self.db,
            list.workspace_id,
            viewer.user_id,
            viewer.sees_all,
        )
        .await?
        .ok_or(AppError::NotFound)?;
        Ok(list)
    }

    pub async fn update(
        &self,
        viewer: Viewer,
        ctx: AuditContext,
        id: Uuid,
        name: Option<String>,
        description: Option<Option<String>>,
    ) -> AppResult<TodoList> {
        let mut tx = self.db.begin().await?;
        let current = repository::find_list(&mut *tx, id)
            .await?
            .ok_or(AppError::NotFound)?;
        crate::access::enforce::require_workspace(&mut *tx, viewer, current.workspace_id).await?;
        if current.archived_at.is_some() {
            return Err(AppError::conflict("Archived todo lists are read-only."));
        }
        let name = match name {
            Some(n) => dto::clean_name(&n)?,
            None => current.name.clone(),
        };
        let description = match description {
            Some(d) => dto::clean_description(d)?,
            None => current.description.clone(),
        };
        let list = repository::update_list(&mut *tx, id, &name, description.as_deref()).await?;
        audit::repository::record(
            &mut *tx,
            &NewAuditEvent::for_workspace(ctx, AuditAction::TodoListUpdated, current.workspace_id)
                .with_details(serde_json::json!({"todo_list_id":id})),
        )
        .await?;
        tx.commit().await?;
        Ok(list)
    }

    pub async fn set_archived(
        &self,
        viewer: Viewer,
        ctx: AuditContext,
        id: Uuid,
        archived: bool,
    ) -> AppResult<TodoList> {
        let mut tx = self.db.begin().await?;
        let current = repository::find_list(&mut *tx, id)
            .await?
            .ok_or(AppError::NotFound)?;
        crate::access::enforce::require_workspace(&mut *tx, viewer, current.workspace_id).await?;
        let list = repository::set_archived(&mut *tx, id, archived).await?;
        let action = if archived {
            AuditAction::TodoListArchived
        } else {
            AuditAction::TodoListRestored
        };
        audit::repository::record(
            &mut *tx,
            &NewAuditEvent::for_workspace(ctx, action, current.workspace_id)
                .with_details(serde_json::json!({"todo_list_id":id})),
        )
        .await?;
        tx.commit().await?;
        Ok(list)
    }
}
