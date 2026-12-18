//! Task-list filter and sort id checks.

use uuid::Uuid;

use super::{DashboardService, required};
use crate::{
    dashboards::{
        config::{SavedParentFilter, SavedSprintFilter, SavedTaskFilter, SavedTaskSort},
        repository::refs,
    },
    error::AppResult,
    tasks::values::TaskSearch,
    validation::Validator,
};

impl DashboardService {
    pub(super) async fn check_task_list(
        &self,
        validator: &mut Validator,
        workspace_id: Uuid,
        group_id: Uuid,
        filter: &SavedTaskFilter,
        sort: &SavedTaskSort,
    ) -> AppResult<()> {
        self.check_group(validator, "configuration.group_id", workspace_id, group_id)
            .await?;
        if let Some(id) = filter.status_id {
            let valid = refs::status_in_workspace(&self.db, id, workspace_id).await?;
            validator.check(
                "configuration.filter.status_id",
                required(valid, "must belong to the dashboard workspace"),
            );
        }
        if let Some(id) = filter.tag_id {
            let valid = refs::tag_in_workspace(&self.db, id, workspace_id).await?;
            validator.check(
                "configuration.filter.tag_id",
                required(valid, "must belong to the dashboard workspace"),
            );
        }
        if let Some(id) = filter.assignee_id {
            let valid = refs::user_in_workspace(&self.db, id, workspace_id).await?;
            validator.check(
                "configuration.filter.assignee_id",
                required(valid, "must belong to the dashboard workspace"),
            );
        }
        if let Some(id) = filter.epic_id {
            let valid = refs::epic_in_workspace(&self.db, id, workspace_id).await?;
            validator.check(
                "configuration.filter.epic_id",
                required(valid, "must belong to the dashboard workspace"),
            );
        }
        if let SavedSprintFilter::Of { id } = filter.sprint {
            let valid = refs::sprint_in_workspace(&self.db, id, workspace_id).await?;
            validator.check(
                "configuration.filter.sprint.id",
                required(valid, "must belong to the dashboard workspace"),
            );
        }
        if let SavedParentFilter::Of { id } | SavedParentFilter::DescendantsOf { id } =
            filter.parent
        {
            let valid = refs::task_in_workspace(&self.db, id, workspace_id).await?;
            validator.check(
                "configuration.filter.parent.id",
                required(valid, "must belong to the dashboard workspace"),
            );
        }
        let mut fields = Vec::new();
        if let Some(id) = filter.field_id {
            fields.push((id, "configuration.filter.field_id"));
        }
        if let SavedTaskSort::Field { field_id } = sort {
            fields.push((*field_id, "configuration.sort.field_id"));
        }
        for (id, field) in fields {
            let valid = refs::field_kind_in_workspace(&self.db, id, workspace_id)
                .await?
                .is_some();
            validator.check(
                field,
                required(valid, "must be an active field of this workspace"),
            );
        }
        if let Some(raw) = filter.search.as_deref() {
            validator.check(
                "configuration.filter.search",
                TaskSearch::parse(raw).map(|_| ()),
            );
        }
        Ok(())
    }
}
