//! Scope and metric-filter id checks.

use uuid::Uuid;

use super::{DashboardService, required};
use crate::{
    dashboards::{
        config::{MetricFilters, ScopeConfig},
        repository::refs,
    },
    error::AppResult,
    validation::Validator,
};

impl DashboardService {
    pub(super) async fn check_scope(
        &self,
        validator: &mut Validator,
        workspace_id: Uuid,
        scope: ScopeConfig,
    ) -> AppResult<()> {
        match scope {
            ScopeConfig::Group { id } => {
                self.check_group(validator, "configuration.scope.id", workspace_id, id)
                    .await?;
            }
            ScopeConfig::Workspace { id } => {
                validator.check(
                    "configuration.scope.id",
                    required(id == workspace_id, "must be the dashboard workspace"),
                );
            }
            ScopeConfig::Sprint { id } => {
                let valid = refs::sprint_in_workspace(&self.db, id, workspace_id).await?;
                validator.check(
                    "configuration.scope.id",
                    required(valid, "must belong to the dashboard workspace"),
                );
            }
            ScopeConfig::Epic { id } => {
                let valid = refs::epic_in_workspace(&self.db, id, workspace_id).await?;
                validator.check(
                    "configuration.scope.id",
                    required(valid, "must belong to the dashboard workspace"),
                );
            }
        }
        Ok(())
    }

    pub(super) async fn check_filters(
        &self,
        validator: &mut Validator,
        workspace_id: Uuid,
        filters: MetricFilters,
    ) -> AppResult<()> {
        if let Some(id) = filters.sprint_id {
            let valid = refs::sprint_in_workspace(&self.db, id, workspace_id).await?;
            validator.check(
                "configuration.filters.sprint_id",
                required(valid, "must belong to the dashboard workspace"),
            );
        }
        if let Some(id) = filters.epic_id {
            let valid = refs::epic_in_workspace(&self.db, id, workspace_id).await?;
            validator.check(
                "configuration.filters.epic_id",
                required(valid, "must belong to the dashboard workspace"),
            );
        }
        if let Some(id) = filters.assignee_id {
            let valid = refs::user_in_workspace(&self.db, id, workspace_id).await?;
            validator.check(
                "configuration.filters.assignee_id",
                required(valid, "must belong to the dashboard workspace"),
            );
        }
        if let Some(id) = filters.tag_id {
            let valid = refs::tag_in_workspace(&self.db, id, workspace_id).await?;
            validator.check(
                "configuration.filters.tag_id",
                required(valid, "must belong to the dashboard workspace"),
            );
        }
        Ok(())
    }

    pub(super) async fn check_group(
        &self,
        validator: &mut Validator,
        field: &'static str,
        workspace_id: Uuid,
        id: Uuid,
    ) -> AppResult<()> {
        let valid = refs::group_in_workspace(&self.db, id, workspace_id).await?;
        validator.check(
            field,
            required(valid, "must belong to the dashboard workspace"),
        );
        Ok(())
    }
}
