use serde_json::Value;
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
    pub async fn list(
        &self,
        viewer: Viewer,
        workspace_id: Uuid,
        kind: Option<TemplateKind>,
        archived: bool,
    ) -> AppResult<Vec<Template>> {
        workspaces::repository::find_visible(
            &self.db,
            workspace_id,
            viewer.user_id,
            viewer.sees_all,
        )
        .await?
        .ok_or(AppError::NotFound)?;
        Ok(repository::list(&self.db, workspace_id, kind, archived).await?)
    }

    pub async fn get(&self, viewer: Viewer, id: Uuid) -> AppResult<Template> {
        let tpl = repository::find(&self.db, id)
            .await?
            .ok_or(AppError::NotFound)?;
        workspaces::repository::find_visible(
            &self.db,
            tpl.workspace_id,
            viewer.user_id,
            viewer.sees_all,
        )
        .await?
        .ok_or(AppError::NotFound)?;
        Ok(tpl)
    }

    #[allow(
        clippy::too_many_arguments,
        reason = "one argument per stored column or request part"
    )]
    pub async fn create(
        &self,
        viewer: Viewer,
        ctx: AuditContext,
        workspace_id: Uuid,
        kind: TemplateKind,
        name: String,
        description: Option<String>,
        payload: Value,
    ) -> AppResult<Template> {
        let name = dto::clean_name(&name)?;
        let description = dto::clean_description(description)?;
        validate_payload(kind, &payload)?;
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
        if repository::count_active(&mut *tx, workspace_id).await? >= 200 {
            return Err(AppError::conflict(
                "A workspace can have at most 200 active templates.",
            ));
        }
        let tpl = repository::insert(
            &mut *tx,
            Uuid::now_v7(),
            workspace_id,
            kind,
            &name,
            description.as_deref(),
            &payload,
            ctx.actor_id,
        )
        .await?;
        audit::repository::record(
            &mut *tx,
            &NewAuditEvent::for_workspace(ctx, AuditAction::TemplateCreated, workspace_id)
                .with_details(serde_json::json!({"template_id":tpl.id,"kind":kind})),
        )
        .await?;
        tx.commit().await?;
        Ok(tpl)
    }

    #[allow(
        clippy::too_many_arguments,
        reason = "one argument per stored column or request part"
    )]
    pub async fn update(
        &self,
        viewer: Viewer,
        ctx: AuditContext,
        id: Uuid,
        name: Option<String>,
        description: Option<Option<String>>,
        payload: Option<Value>,
    ) -> AppResult<Template> {
        let mut tx = self.db.begin().await?;
        let current = repository::find(&mut *tx, id)
            .await?
            .ok_or(AppError::NotFound)?;
        crate::access::enforce::require_workspace(&mut *tx, viewer, current.workspace_id).await?;
        if current.archived_at.is_some() {
            return Err(AppError::conflict("Archived templates are read-only."));
        }
        let name = match name {
            Some(n) => dto::clean_name(&n)?,
            None => current.name.clone(),
        };
        let description = match description {
            Some(d) => dto::clean_description(d)?,
            None => current.description.clone(),
        };
        let payload = payload.unwrap_or(current.payload.clone());
        validate_payload(current.kind, &payload)?;
        let tpl = repository::update(&mut *tx, id, &name, description.as_deref(), &payload).await?;
        audit::repository::record(
            &mut *tx,
            &NewAuditEvent::for_workspace(ctx, AuditAction::TemplateUpdated, current.workspace_id)
                .with_details(serde_json::json!({"template_id":id})),
        )
        .await?;
        tx.commit().await?;
        Ok(tpl)
    }

    pub async fn set_archived(
        &self,
        viewer: Viewer,
        ctx: AuditContext,
        id: Uuid,
        archived: bool,
    ) -> AppResult<Template> {
        let mut tx = self.db.begin().await?;
        let current = repository::find(&mut *tx, id)
            .await?
            .ok_or(AppError::NotFound)?;
        crate::access::enforce::require_workspace(&mut *tx, viewer, current.workspace_id).await?;
        let tpl = repository::set_archived(&mut *tx, id, archived).await?;
        let action = if archived {
            AuditAction::TemplateArchived
        } else {
            AuditAction::TemplateRestored
        };
        audit::repository::record(
            &mut *tx,
            &NewAuditEvent::for_workspace(ctx, action, current.workspace_id)
                .with_details(serde_json::json!({"template_id":id})),
        )
        .await?;
        tx.commit().await?;
        Ok(tpl)
    }
}

pub(super) fn validate_payload(kind: TemplateKind, payload: &Value) -> AppResult<()> {
    if !payload.is_object() {
        return Err(AppError::field("payload", "payload must be an object"));
    }
    if let TemplateKind::TodoList = kind
        && let Some(items) = payload.get("items")
    {
        let arr = items
            .as_array()
            .ok_or_else(|| AppError::field("payload.items", "items must be an array"))?;
        if arr.len() > 200 {
            return Err(AppError::field("payload.items", "too many items"));
        }
    }
    Ok(())
}
