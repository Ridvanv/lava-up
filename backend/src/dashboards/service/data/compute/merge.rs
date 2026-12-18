//! Shared conversions and additions across the visible group scopes.

use crate::{
    dashboards::{
        config::{MetricFilters, SavedTaskSort},
        dto::{EpicTimeResponse, StatusCountResponse, WorkloadRow},
        repository::metrics,
    },
    progress::{CategoryCounts, Progress},
    reporting::dto::UserTimeResponse,
};

pub(super) fn task_filters(filters: MetricFilters) -> crate::reporting::model::TaskFilters {
    crate::reporting::model::TaskFilters {
        sprint_id: filters.sprint_id,
        epic_id: filters.epic_id,
        assignee_id: filters.assignee_id,
        tag_id: filters.tag_id,
        kind: None,
    }
}

pub(super) fn task_order(sort: SavedTaskSort) -> crate::tasks::order::TaskOrder {
    use crate::tasks::order::{TaskOrder, TaskSort};
    match sort {
        SavedTaskSort::Position => TaskOrder::by(TaskSort::Position),
        SavedTaskSort::DueDate => TaskOrder::by(TaskSort::DueDate),
        SavedTaskSort::StartDate => TaskOrder::by(TaskSort::StartDate),
        SavedTaskSort::Priority => TaskOrder::by(TaskSort::Priority),
        SavedTaskSort::Created => TaskOrder::by(TaskSort::Created),
        SavedTaskSort::Field { field_id } => TaskOrder {
            sort: TaskSort::Field,
            field_id: Some(field_id),
        },
    }
}

pub(super) fn merge_progress(total: &mut Progress, part: Progress) {
    merge_counts(&mut total.tasks, part.tasks);
    merge_counts(&mut total.points, part.points);
}

fn merge_counts(total: &mut CategoryCounts, part: CategoryCounts) {
    total.not_started += part.not_started;
    total.active += part.active;
    total.completed += part.completed;
    total.cancelled += part.cancelled;
}

pub(super) fn merge_status(rows: &mut Vec<StatusCountResponse>, row: metrics::StatusRow) {
    if let Some(existing) = rows.iter_mut().find(|item| item.status_id == row.id) {
        existing.task_count += row.task_count;
        existing.points += row.points;
    } else {
        rows.push(StatusCountResponse {
            status_id: row.id,
            name: row.name,
            category: row.category,
            task_count: row.task_count,
            points: row.points,
        });
    }
}

pub(super) fn merge_workload(rows: &mut Vec<WorkloadRow>, row: metrics::WorkloadRow) {
    if let Some(existing) = rows.iter_mut().find(|item| item.user_id == row.user_id) {
        existing.open_tasks += row.open_tasks;
        existing.open_points += row.open_points;
    } else {
        rows.push(WorkloadRow {
            user_id: row.user_id,
            display_name: row.display_name,
            open_tasks: row.open_tasks,
            open_points: row.open_points,
        });
    }
}

pub(super) fn merge_user_time(rows: &mut Vec<UserTimeResponse>, row: UserTimeResponse) {
    if let Some(existing) = rows.iter_mut().find(|item| item.user_id == row.user_id) {
        existing.seconds += row.seconds;
    } else {
        rows.push(row);
    }
}

pub(super) fn merge_epic_time(rows: &mut Vec<EpicTimeResponse>, row: metrics::EpicTimeRow) {
    if let Some(existing) = rows.iter_mut().find(|item| item.epic_id == row.epic_id) {
        existing.seconds += row.seconds;
    } else {
        rows.push(EpicTimeResponse {
            epic_id: row.epic_id,
            name: row.name,
            seconds: row.seconds,
        });
    }
}
