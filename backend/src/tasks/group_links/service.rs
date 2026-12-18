use sqlx::PgPool;
use uuid::Uuid;

use super::{model::TaskGroupLink, repository};
use crate::{
    audit::{self, AuditAction, AuditContext, NewAuditEvent},
    error::{AppError, AppResult},
    groups, tasks,
    workspaces::model::Viewer,
};

#[derive(Clone)]
pub struct TaskGroupLinkService {
    db: PgPool,
    tasks: tasks::TaskService,
    groups: groups::GroupService,
}

impl TaskGroupLinkService {
    pub fn new(db: PgPool, tasks: tasks::TaskService, groups: groups::GroupService) -> Self {
        Self { db, tasks, groups }
    }

    pub async fn list(&self, viewer: Viewer, task_id: Uuid) -> AppResult<Vec<TaskGroupLink>> {
        self.tasks.get(viewer, task_id).await?;
        Ok(repository::list_for_task(&self.db, task_id).await?)
    }

    pub async fn create(
        &self,
        viewer: Viewer,
        ctx: AuditContext,
        task_id: Uuid,
        group_id: Uuid,
    ) -> AppResult<TaskGroupLink> {
        let task = self.tasks.get(viewer, task_id).await?;
        let target = self.groups.get(viewer, group_id).await?;
        if target.workspace_id != task.workspace_id {
            return Err(AppError::conflict(
                "Task links are same-workspace only in v1.",
            ));
        }
        if target.id == task.group_id {
            return Err(AppError::conflict("Task is already in its home group."));
        }
        if target.is_archived() {
            return Err(AppError::conflict(
                "Cannot link a task into an archived group.",
            ));
        }
        let mut tx = self.db.begin().await?;
        crate::access::enforce::require_workspace(&mut *tx, viewer, task.workspace_id).await?;
        let created = repository::insert(&mut *tx, task_id, group_id, ctx.actor_id).await?;
        if created {
            audit::repository::record(
                &mut *tx,
                &NewAuditEvent::for_group(
                    ctx,
                    AuditAction::TaskListLinkCreated,
                    task.workspace_id,
                    group_id,
                )
                .with_details(serde_json::json!({"task_id": task_id, "group_id": group_id})),
            )
            .await?;
        }
        tx.commit().await?;
        repository::list_for_task(&self.db, task_id)
            .await?
            .into_iter()
            .find(|l| l.group_id == group_id)
            .ok_or(AppError::NotFound)
    }

    pub async fn delete(
        &self,
        viewer: Viewer,
        ctx: AuditContext,
        task_id: Uuid,
        group_id: Uuid,
    ) -> AppResult<()> {
        let task = self.tasks.get(viewer, task_id).await?;
        let mut tx = self.db.begin().await?;
        crate::access::enforce::require_workspace(&mut *tx, viewer, task.workspace_id).await?;
        let deleted = repository::delete(&mut *tx, task_id, group_id).await?;
        if deleted {
            audit::repository::record(
                &mut *tx,
                &NewAuditEvent::for_group(
                    ctx,
                    AuditAction::TaskListLinkRemoved,
                    task.workspace_id,
                    group_id,
                )
                .with_details(serde_json::json!({"task_id": task_id, "group_id": group_id})),
            )
            .await?;
        }
        tx.commit().await?;
        Ok(())
    }
}
