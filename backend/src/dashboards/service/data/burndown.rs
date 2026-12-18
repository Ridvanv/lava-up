//! A burndown series replayed from status-change activity. The line is the
//! work remaining at the end of each sprint day, using today's categories for
//! the statuses recorded at that time.

use std::collections::HashMap;

use sqlx::PgPool;
use time::OffsetDateTime;
use uuid::Uuid;

use crate::{
    dashboards::{
        dto::{BurndownPoint, SprintBurndownData},
        repository::{metrics, refs},
    },
    error::{AppError, AppResult},
    groups,
    reporting::repository::scope,
    statuses::model::StatusCategory,
    workspaces::model::Viewer,
};

#[derive(Default)]
struct TaskHistory {
    points: i64,
    current: Uuid,
    /// (date, from status, to status) for each recorded status change.
    changes: Vec<(time::Date, Uuid, Uuid)>,
}

pub(super) async fn compute(
    db: &PgPool,
    viewer: Viewer,
    dashboard: &crate::dashboards::model::Dashboard,
    sprint_id: Uuid,
) -> AppResult<SprintBurndownData> {
    if !refs::sprint_in_workspace(db, sprint_id, dashboard.workspace_id).await? {
        return Err(AppError::field(
            "configuration.sprint_id",
            "must belong to the dashboard workspace",
        ));
    }
    let group_id = scope::sprint_group(db, sprint_id)
        .await?
        .ok_or(AppError::NotFound)?;
    groups::repository::find_visible(db, group_id, viewer.user_id, viewer.sees_all)
        .await?
        .ok_or(AppError::NotFound)?;
    let info = metrics::sprint_info(db, sprint_id)
        .await?
        .ok_or(AppError::NotFound)?;
    let categories: HashMap<Uuid, StatusCategory> = metrics::status_categories(db, group_id)
        .await?
        .into_iter()
        .map(|row| (row.id, row.category))
        .collect();

    let mut history: HashMap<Uuid, TaskHistory> = HashMap::new();
    for row in metrics::burndown_tasks(db, sprint_id).await? {
        let entry = history.entry(row.task_id).or_insert_with(|| TaskHistory {
            points: i64::from(row.points),
            current: row.current_status,
            changes: Vec::new(),
        });
        if let (Some(at), Some(from), Some(to)) = (row.occurred_at, row.from_status, row.to_status)
            && let (Ok(from_id), Ok(to_id)) = (Uuid::parse_str(&from), Uuid::parse_str(&to))
        {
            entry.changes.push((at.date(), from_id, to_id));
        }
    }
    let total_tasks = history.len() as i64;
    let total_points = history.values().map(|task| task.points).sum();

    let today = OffsetDateTime::now_utc().date();
    let last = if today < info.start_date {
        info.start_date
    } else {
        std::cmp::min(info.end_date, today)
    };
    let mut date = info.start_date;
    let mut series = Vec::new();
    while date <= last && series.len() < 366 {
        let mut completed_tasks = 0;
        let mut completed_points = 0;
        let mut cancelled_points = 0;
        let mut closed_tasks = 0;
        for task in history.values() {
            let initial = task
                .changes
                .iter()
                .find(|(at, _, _)| *at >= info.start_date)
                .map(|(_, from, _)| *from)
                .unwrap_or(task.current);
            let status = task
                .changes
                .iter()
                .rev()
                .find(|(at, _, _)| *at <= date)
                .map(|(_, _, to)| *to)
                .unwrap_or(initial);
            match categories.get(&status) {
                Some(StatusCategory::Completed) => {
                    completed_tasks += 1;
                    completed_points += task.points;
                    closed_tasks += 1;
                }
                Some(StatusCategory::Cancelled) => {
                    cancelled_points += task.points;
                    closed_tasks += 1;
                }
                _ => {}
            }
        }
        series.push(BurndownPoint {
            date,
            remaining_tasks: total_tasks - closed_tasks,
            remaining_points: total_points - completed_points - cancelled_points,
            completed_tasks,
            completed_points,
        });
        let Some(next) = date.next_day() else {
            break;
        };
        date = next;
    }
    Ok(SprintBurndownData {
        sprint_id: info.id,
        name: info.name,
        total_tasks,
        total_points,
        series,
    })
}
