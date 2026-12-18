use serde_json::{Value, json};
use uuid::Uuid;

use super::TemplateService;
use crate::{
    audit::{self, AuditAction, AuditContext, NewAuditEvent},
    error::{AppError, AppResult},
    templates::{
        dto,
        model::{Template, TemplateKind},
        repository,
    },
    workspaces::{self, model::Viewer},
};

impl TemplateService {
    pub async fn instantiate(
        &self,
        viewer: Viewer,
        ctx: AuditContext,
        id: Uuid,
        _target_id: Option<Uuid>,
        title: Option<String>,
    ) -> AppResult<Value> {
        let mut tx = self.db.begin().await?;
        let tpl = repository::find(&mut *tx, id)
            .await?
            .ok_or(AppError::NotFound)?;
        workspaces::repository::lock_visible_shared(
            &mut *tx,
            tpl.workspace_id,
            viewer.user_id,
            viewer.sees_all,
        )
        .await?
        .ok_or(AppError::NotFound)?;
        crate::access::enforce::require_workspace(&mut *tx, viewer, tpl.workspace_id).await?;
        if tpl.archived_at.is_some() {
            return Err(AppError::conflict(
                "Archived templates cannot be instantiated.",
            ));
        }
        let result = match tpl.kind {
            TemplateKind::TodoList => {
                Self::instantiate_todo_list(&mut tx, &tpl, ctx, title).await?
            }
            TemplateKind::Task
            | TemplateKind::Checklist
            | TemplateKind::StatusSet
            | TemplateKind::Doc => {
                return Err(AppError::conflict(
                    "This template kind cannot be instantiated yet.",
                ));
            }
        };
        audit::repository::record(
            &mut *tx,
            &NewAuditEvent::for_workspace(ctx, AuditAction::TemplateInstantiated, tpl.workspace_id)
                .with_details(json!({"template_id":tpl.id,"kind":tpl.kind})),
        )
        .await?;
        tx.commit().await?;
        Ok(result)
    }

    async fn instantiate_todo_list(
        tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
        tpl: &Template,
        ctx: AuditContext,
        title: Option<String>,
    ) -> AppResult<Value> {
        let name = title
            .map(|t| t.trim().to_owned())
            .filter(|t| !t.is_empty())
            .unwrap_or_else(|| tpl.name.clone());
        let name = dto::clean_name(&name)?;
        let items = tpl
            .payload
            .get("items")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        if crate::todo_lists::repository::count_lists(&mut **tx, tpl.workspace_id).await? >= 100 {
            return Err(AppError::conflict(
                "A workspace can have at most 100 active todo lists.",
            ));
        }
        let list = crate::todo_lists::repository::insert_list(
            &mut **tx,
            Uuid::now_v7(),
            tpl.workspace_id,
            &name,
            tpl.description.as_deref(),
            ctx.actor_id,
        )
        .await?;
        for (i, item) in items.iter().take(200).enumerate() {
            let text = item
                .get("text")
                .and_then(Value::as_str)
                .unwrap_or("")
                .trim();
            if text.is_empty() {
                continue;
            }
            let text = crate::todo_lists::dto::clean_text(text)?;
            crate::todo_lists::repository::insert_item(
                &mut **tx,
                Uuid::now_v7(),
                list.id,
                tpl.workspace_id,
                &text,
                (i as i32) + 1,
                ctx.actor_id,
            )
            .await?;
        }
        Ok(json!({"kind":"todo_list","todo_list_id":list.id}))
    }
}
