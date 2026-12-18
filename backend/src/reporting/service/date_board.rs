//! Date board and hidden-field filtering for reporting responses.

use std::collections::{HashMap, HashSet};

use uuid::Uuid;

use crate::{
    access::model::Feature,
    error::{AppError, AppResult},
    groups::repository,
    reporting::{
        dto::DateBoardParts,
        model::{DateBoard, DateBucket},
        repository::{board, scope},
    },
    tasks::repository as tasks,
    workspaces::model::Viewer,
};

use super::ReportingService;

impl ReportingService {
    pub(super) async fn filter_hidden_fields(
        &self,
        viewer: Viewer,
        tasks: &mut [crate::tasks::model::Task],
    ) -> AppResult<()> {
        if tasks.is_empty() || viewer.is_system() || viewer.role == crate::users::model::Role::Admin
        {
            return Ok(());
        }
        let mut by_workspace: HashMap<Uuid, bool> = HashMap::new();
        for task in tasks.iter() {
            by_workspace.entry(task.workspace_id).or_insert(false);
        }
        for (workspace_id, include) in by_workspace.iter_mut() {
            *include =
                crate::access::enforce::include_manager_fields(&self.db, viewer, *workspace_id)
                    .await?;
        }
        for task in tasks.iter_mut() {
            let include = by_workspace
                .get(&task.workspace_id)
                .copied()
                .unwrap_or(false);
            if !include {
                let visible: HashSet<Uuid> = crate::access::repository::visible_field_ids(
                    &self.db,
                    task.workspace_id,
                    false,
                )
                .await?
                .into_iter()
                .collect();
                task.fields.0.retain(|f| visible.contains(&f.field_id));
            }
        }
        Ok(())
    }

    /// Due-date columns, with empty buckets and the first cards of each.
    pub async fn date_board(
        &self,
        viewer: Viewer,
        group_id: Uuid,
        parts: DateBoardParts,
    ) -> AppResult<DateBoard> {
        let group = repository::find_visible(&self.db, group_id, viewer.user_id, viewer.sees_all)
            .await?
            .ok_or(AppError::NotFound)?;
        self.access
            .require_feature(group.workspace_id, Feature::Reporting)
            .await?;
        let rows = board::buckets(
            &self.db,
            group_id,
            parts.range,
            parts.bucket,
            parts.filters,
            parts.page,
        )
        .await?;
        let ids: Vec<Uuid> = rows
            .iter()
            .flat_map(|row| row.task_ids.0.iter().copied())
            .collect();
        let mut tasks = tasks::find_many(&self.db, &ids).await?;
        self.filter_hidden_fields(viewer, &mut tasks).await?;
        let buckets = rows
            .into_iter()
            .map(|row| {
                let cards: Vec<_> = row
                    .task_ids
                    .0
                    .iter()
                    .filter_map(|id| tasks.iter().find(|task| task.id == *id).cloned())
                    .collect();
                DateBucket {
                    start: row.start,
                    task_count: row.task_count,
                    points: row.points,
                    tasks: cards,
                }
            })
            .collect();
        Ok(DateBoard {
            time_zone: scope::group_time_zone(&self.db, group_id).await?,
            buckets,
        })
    }
}
