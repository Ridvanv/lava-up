//! The board: a group's tasks in one column per status, with totals and
//! progress, in a fixed number of queries (statuses, ranked entries, tasks)
//! however many columns there are.

use std::collections::HashMap;

use uuid::Uuid;

use super::TaskService;
use crate::{
    error::AppResult,
    pagination::SortedPageRequest,
    progress::{CategoryCounts, Progress},
    statuses::{
        self,
        model::{Status, StatusCategory},
    },
    tasks::{
        model::Task,
        repository::{
            self,
            board::{self, BoardFilter},
        },
    },
    workspaces::model::Viewer,
};

/// One status column: its totals and its first tasks (up to the page's
/// fetch limit, so the caller can tell whether more exist).
pub struct BoardColumn {
    pub status: Status,
    pub task_count: i64,
    pub points: i64,
    pub tasks: Vec<Task>,
}

pub struct Board {
    pub columns: Vec<BoardColumn>,
    /// Of every task on the board, from the columns' categories.
    pub progress: Progress,
}

impl TaskService {
    /// The group's active statuses as columns in board order, followed by
    /// any archived status that tasks on the board still have. `404` if the
    /// group is not visible.
    pub async fn board(
        &self,
        viewer: Viewer,
        group_id: Uuid,
        filter: BoardFilter,
        page: SortedPageRequest,
    ) -> AppResult<Board> {
        let group = self.ensure_group_visible(viewer, group_id).await?;
        let include_manager =
            crate::access::enforce::include_manager_fields(&self.db, viewer, group.workspace_id)
                .await?;
        let mut statuses = statuses::repository::list(&self.db, group_id, false).await?;
        let entries = board::entries(&self.db, group_id, filter, page.fetch_limit()).await?;
        if entries
            .iter()
            .any(|entry| !statuses.iter().any(|status| status.id == entry.status_id))
        {
            let archived = statuses::repository::list(&self.db, group_id, true).await?;
            statuses.extend(
                archived
                    .into_iter()
                    .filter(|status| entries.iter().any(|entry| entry.status_id == status.id)),
            );
        }
        let ids: Vec<Uuid> = entries.iter().map(|entry| entry.id).collect();
        let mut tasks: HashMap<Uuid, Task> =
            repository::find_many_with_visibility(&self.db, &ids, include_manager)
                .await?
                .into_iter()
                .map(|task| (task.id, task))
                .collect();

        let mut progress = Progress::default();
        let columns = statuses
            .into_iter()
            .map(|status| {
                let column: Vec<_> = entries
                    .iter()
                    .filter(|entry| entry.status_id == status.id)
                    .collect();
                let (task_count, points) = column
                    .first()
                    .map_or((0, 0), |entry| (entry.column_tasks, entry.column_points));
                add(&mut progress.tasks, status.category, task_count);
                add(&mut progress.points, status.category, points);
                let column_tasks = column
                    .iter()
                    .filter_map(|entry| tasks.remove(&entry.id))
                    .collect();
                BoardColumn {
                    status,
                    task_count,
                    points,
                    tasks: column_tasks,
                }
            })
            .collect();
        Ok(Board { columns, progress })
    }
}

fn add(counts: &mut CategoryCounts, category: StatusCategory, amount: i64) {
    let slot = match category {
        StatusCategory::NotStarted => &mut counts.not_started,
        StatusCategory::Active => &mut counts.active,
        StatusCategory::Completed => &mut counts.completed,
        StatusCategory::Cancelled => &mut counts.cancelled,
    };
    *slot += amount;
}
