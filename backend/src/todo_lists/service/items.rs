use uuid::Uuid;

use super::TodoListService;
use crate::{
    audit::{self, AuditAction, AuditContext, NewAuditEvent},
    error::{AppError, AppResult},
    todo_lists::{dto, model::TodoItem, repository},
    workspaces::model::Viewer,
};

impl TodoListService {
    pub async fn list_items(&self, viewer: Viewer, todo_list_id: Uuid) -> AppResult<Vec<TodoItem>> {
        self.get(viewer, todo_list_id).await?;
        Ok(repository::list_items(&self.db, todo_list_id).await?)
    }

    pub async fn create_item(
        &self,
        viewer: Viewer,
        ctx: AuditContext,
        todo_list_id: Uuid,
        text: String,
    ) -> AppResult<TodoItem> {
        let text = dto::clean_text(&text)?;
        let mut tx = self.db.begin().await?;
        let list = repository::find_list(&mut *tx, todo_list_id)
            .await?
            .ok_or(AppError::NotFound)?;
        crate::access::enforce::require_workspace(&mut *tx, viewer, list.workspace_id).await?;
        if list.archived_at.is_some() {
            return Err(AppError::conflict("Archived todo lists are read-only."));
        }
        if repository::count_items(&mut *tx, todo_list_id).await? >= 200 {
            return Err(AppError::conflict(
                "A todo list can have at most 200 items.",
            ));
        }
        let pos = repository::next_position(&mut *tx, todo_list_id).await?;
        let item = repository::insert_item(
            &mut *tx,
            Uuid::now_v7(),
            todo_list_id,
            list.workspace_id,
            &text,
            pos,
            ctx.actor_id,
        )
        .await?;
        audit::repository::record(
            &mut *tx,
            &NewAuditEvent::for_workspace(ctx, AuditAction::TodoItemCreated, list.workspace_id)
                .with_details(serde_json::json!({"todo_list_id":todo_list_id,"item_id":item.id})),
        )
        .await?;
        tx.commit().await?;
        Ok(item)
    }

    pub async fn update_item(
        &self,
        viewer: Viewer,
        ctx: AuditContext,
        item_id: Uuid,
        text: Option<String>,
        done: Option<bool>,
    ) -> AppResult<TodoItem> {
        let mut tx = self.db.begin().await?;
        let item = repository::find_item(&mut *tx, item_id)
            .await?
            .ok_or(AppError::NotFound)?;
        let list = repository::find_list(&mut *tx, item.todo_list_id)
            .await?
            .ok_or(AppError::NotFound)?;
        crate::access::enforce::require_workspace(&mut *tx, viewer, list.workspace_id).await?;
        if list.archived_at.is_some() {
            return Err(AppError::conflict("Archived todo lists are read-only."));
        }
        let text = match text {
            Some(t) => dto::clean_text(&t)?,
            None => item.text.clone(),
        };
        let done = done.unwrap_or(item.done);
        let item = repository::update_item(&mut *tx, item_id, &text, done, item.position).await?;
        audit::repository::record(
            &mut *tx,
            &NewAuditEvent::for_workspace(ctx, AuditAction::TodoItemUpdated, list.workspace_id)
                .with_details(serde_json::json!({"todo_list_id":list.id,"item_id":item_id})),
        )
        .await?;
        tx.commit().await?;
        Ok(item)
    }

    pub async fn delete_item(
        &self,
        viewer: Viewer,
        ctx: AuditContext,
        item_id: Uuid,
    ) -> AppResult<()> {
        let mut tx = self.db.begin().await?;
        let item = repository::find_item(&mut *tx, item_id)
            .await?
            .ok_or(AppError::NotFound)?;
        let list = repository::find_list(&mut *tx, item.todo_list_id)
            .await?
            .ok_or(AppError::NotFound)?;
        crate::access::enforce::require_workspace(&mut *tx, viewer, list.workspace_id).await?;
        if list.archived_at.is_some() {
            return Err(AppError::conflict("Archived todo lists are read-only."));
        }
        repository::delete_item(&mut *tx, item_id).await?;
        audit::repository::record(
            &mut *tx,
            &NewAuditEvent::for_workspace(ctx, AuditAction::TodoItemDeleted, list.workspace_id)
                .with_details(serde_json::json!({"todo_list_id":list.id,"item_id":item_id})),
        )
        .await?;
        tx.commit().await?;
        Ok(())
    }
}
