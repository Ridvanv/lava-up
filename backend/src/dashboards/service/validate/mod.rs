//! Save-time validation: every referenced id must belong to the dashboard's
//! workspace. This runs before `configuration` is serialized to storage.

mod scope;
mod task_list;

use uuid::Uuid;

use super::DashboardService;
use crate::{
    dashboards::{config::WidgetConfig, repository::refs},
    error::AppResult,
    validation::Validator,
};

impl DashboardService {
    pub(super) async fn validate_widget_config(
        &self,
        workspace_id: Uuid,
        config: &WidgetConfig,
    ) -> AppResult<()> {
        let mut validator = Validator::default();
        match config {
            WidgetConfig::StatusBreakdown { scope, filters, .. }
            | WidgetConfig::Workload { scope, filters }
            | WidgetConfig::TimeTracked { scope, filters, .. }
            | WidgetConfig::CustomFieldSummary { scope, filters, .. } => {
                self.check_scope(&mut validator, workspace_id, *scope)
                    .await?;
                self.check_filters(&mut validator, workspace_id, *filters)
                    .await?;
                if let WidgetConfig::CustomFieldSummary { field_id, .. } = config {
                    let kind =
                        refs::field_kind_in_workspace(&self.db, *field_id, workspace_id).await?;
                    let valid = matches!(kind.as_deref(), Some("number" | "dropdown"));
                    validator.check(
                        "configuration.field_id",
                        required(
                            valid,
                            "must be an active number or dropdown field of this workspace",
                        ),
                    );
                }
            }
            WidgetConfig::SprintBurndown { sprint_id } => {
                let valid = refs::sprint_in_workspace(&self.db, *sprint_id, workspace_id).await?;
                validator.check(
                    "configuration.sprint_id",
                    required(valid, "must belong to the dashboard workspace"),
                );
            }
            WidgetConfig::TaskList {
                group_id,
                filter,
                sort,
                ..
            } => {
                self.check_task_list(&mut validator, workspace_id, *group_id, filter, sort)
                    .await?;
            }
            WidgetConfig::Note { .. } => {}
        }
        if validator.has_errors() {
            return Err(validator.into_error());
        }
        Ok(())
    }
}

pub(super) fn required(valid: bool, message: &'static str) -> Result<(), String> {
    if valid {
        Ok(())
    } else {
        Err(message.to_owned())
    }
}
