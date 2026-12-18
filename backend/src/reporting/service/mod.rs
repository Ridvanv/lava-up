//! Check access, then derive every number from Postgres.

mod date_board;

use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    access::{model::Feature, service::AccessService},
    error::{AppError, AppResult},
    groups::repository,
    reporting::{
        export,
        model::{Overview, Scope, TaskFilters},
        repository::{fields, history, overview, scope},
    },
    workspaces::{model::Viewer, repository as workspaces},
};

/// Read-only reporting service, shared by the JSON and `.xlsx` endpoints.
#[derive(Clone)]
pub struct ReportingService {
    db: PgPool,
    access: AccessService,
}

impl ReportingService {
    pub fn new(db: PgPool, access: AccessService) -> Self {
        Self { db, access }
    }

    async fn include_manager_fields(&self, viewer: Viewer, target: Scope) -> AppResult<bool> {
        if viewer.is_system() || viewer.role == crate::users::model::Role::Admin {
            return Ok(true);
        }
        let workspace_id = match target {
            Scope::Workspace(id) => id,
            Scope::Group(id) => {
                repository::find_visible(&self.db, id, viewer.user_id, viewer.sees_all)
                    .await?
                    .ok_or(AppError::NotFound)?
                    .workspace_id
            }
            Scope::Sprint(id) => {
                let group_id = scope::sprint_group(&self.db, id)
                    .await?
                    .ok_or(AppError::NotFound)?;
                repository::find_visible(&self.db, group_id, viewer.user_id, viewer.sees_all)
                    .await?
                    .ok_or(AppError::NotFound)?
                    .workspace_id
            }
            Scope::Epic(id) => {
                let group_id = scope::epic_group(&self.db, id)
                    .await?
                    .ok_or(AppError::NotFound)?;
                repository::find_visible(&self.db, group_id, viewer.user_id, viewer.sees_all)
                    .await?
                    .ok_or(AppError::NotFound)?
                    .workspace_id
            }
        };
        crate::access::enforce::include_manager_fields(&self.db, viewer, workspace_id).await
    }

    /// The group id of a group-ish scope, for history and date boards. A
    /// workspace scope has none. Hidden resources are `404`, never `403`.
    async fn ensure_visible(&self, viewer: Viewer, target: Scope) -> AppResult<Option<Uuid>> {
        let (workspace_id, group_id) = match target {
            Scope::Group(id) => {
                let group = repository::find_visible(&self.db, id, viewer.user_id, viewer.sees_all)
                    .await?
                    .ok_or(AppError::NotFound)?;
                (group.workspace_id, Some(id))
            }
            Scope::Workspace(id) => {
                workspaces::find_visible(&self.db, id, viewer.user_id, viewer.sees_all)
                    .await?
                    .ok_or(AppError::NotFound)?;
                (id, None)
            }
            Scope::Sprint(id) => {
                let group_id = scope::sprint_group(&self.db, id)
                    .await?
                    .ok_or(AppError::NotFound)?;
                let group =
                    repository::find_visible(&self.db, group_id, viewer.user_id, viewer.sees_all)
                        .await?
                        .ok_or(AppError::NotFound)?;
                (group.workspace_id, Some(group_id))
            }
            Scope::Epic(id) => {
                let group_id = scope::epic_group(&self.db, id)
                    .await?
                    .ok_or(AppError::NotFound)?;
                let group =
                    repository::find_visible(&self.db, group_id, viewer.user_id, viewer.sees_all)
                        .await?
                        .ok_or(AppError::NotFound)?;
                (group.workspace_id, Some(group_id))
            }
        };
        self.access
            .require_feature(workspace_id, Feature::Reporting)
            .await?;
        Ok(group_id)
    }

    /// All metrics for one scope, with the caller's filters applied.
    pub async fn overview(
        &self,
        viewer: Viewer,
        target: Scope,
        filters: TaskFilters,
    ) -> AppResult<Overview> {
        let group_id = self.ensure_visible(viewer, target).await?;
        let include_manager = self.include_manager_fields(viewer, target).await?;
        let progress = overview::progress(&self.db, target, filters).await?;
        let summary = overview::summary(&self.db, target, filters).await?;
        let by_user = overview::spent_by_user(&self.db, target, filters).await?;
        let fields = fields::summaries(&self.db, target, filters, include_manager).await?;
        let sprint_history = match (target, group_id) {
            (Scope::Sprint(_), Some(group_id)) => history::of_group(&self.db, group_id).await?,
            _ => Vec::new(),
        };
        Ok(Overview {
            progress,
            total_tasks: summary.total_tasks,
            unassigned_tasks: summary.unassigned_tasks,
            time: overview::time_summary(summary, by_user),
            fields,
            sprint_history,
        })
    }

    /// The same metrics as an `.xlsx` workbook.
    pub async fn export(
        &self,
        viewer: Viewer,
        target: Scope,
        filters: TaskFilters,
    ) -> AppResult<Vec<u8>> {
        self.export_xlsx(viewer, target, filters).await
    }

    pub async fn export_xlsx(
        &self,
        viewer: Viewer,
        target: Scope,
        filters: TaskFilters,
    ) -> AppResult<Vec<u8>> {
        let overview = self.overview(viewer, target, filters).await?;
        export::workbook(&overview).map_err(|error| AppError::Internal(anyhow::Error::new(error)))
    }

    /// Same auth and filter path as the JSON and XLSX exports.
    pub async fn export_pdf(
        &self,
        viewer: Viewer,
        target: Scope,
        filters: TaskFilters,
    ) -> AppResult<Vec<u8>> {
        let overview = self.overview(viewer, target, filters).await?;
        export::pdf::document(&overview).map_err(|e| AppError::Internal(anyhow::anyhow!(e)))
    }
}
