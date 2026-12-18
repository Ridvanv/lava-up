//! SQL for totals over stopped time entries. A running timer adds nothing
//! until it stops. Durations are whole seconds, computed in PostgreSQL.

use sqlx::PgExecutor;
use uuid::Uuid;

use crate::{
    tasks::tracking::{
        model::{Period, PeriodTotal, TaskTotal, UserTotal},
        values::DayRange,
    },
    workspaces::model::Viewer,
};

/// The time zone of the workspace a task belongs to, or `None` if the task
/// does not exist.
pub async fn time_zone_of_task(
    executor: impl PgExecutor<'_>,
    task_id: Uuid,
) -> Result<Option<String>, sqlx::Error> {
    sqlx::query_file_scalar!(
        "queries/tasks/tracking/totals/time_zone_of_task.sql",
        task_id,
    )
    .fetch_optional(executor)
    .await
}

/// What each user logged on the task and its subtasks.
pub async fn spent_by_user(
    executor: impl PgExecutor<'_>,
    task_id: Uuid,
) -> Result<Vec<UserTotal>, sqlx::Error> {
    sqlx::query_file_as!(
        UserTotal,
        "queries/tasks/tracking/totals/spent_by_user.sql",
        task_id,
    )
    .fetch_all(executor)
    .await
}

/// The seconds logged on the task and its subtasks per day or per week
/// (Monday), in the given time zone.
pub async fn spent_by_period(
    executor: impl PgExecutor<'_>,
    task_id: Uuid,
    time_zone: &str,
    period: Period,
) -> Result<Vec<PeriodTotal>, sqlx::Error> {
    sqlx::query_file_as!(
        PeriodTotal,
        "queries/tasks/tracking/totals/spent_by_period.sql",
        task_id,
        period.unit(),
        time_zone,
    )
    .fetch_all(executor)
    .await
}

/// The viewer's own seconds per day or per week over the range, on tasks the
/// viewer can see.
pub async fn my_spent_by_period(
    executor: impl PgExecutor<'_>,
    viewer: Viewer,
    days: DayRange,
    period: Period,
) -> Result<Vec<PeriodTotal>, sqlx::Error> {
    sqlx::query_file_as!(
        PeriodTotal,
        "queries/tasks/tracking/totals/my_spent_by_period.sql",
        viewer.user_id,
        period.unit(),
        days.from,
        days.to,
        viewer.sees_all,
    )
    .fetch_all(executor)
    .await
}

/// The viewer's own seconds per task over the range, on tasks the viewer can see.
pub async fn my_spent_by_task(
    executor: impl PgExecutor<'_>,
    viewer: Viewer,
    days: DayRange,
) -> Result<Vec<TaskTotal>, sqlx::Error> {
    sqlx::query_file_as!(
        TaskTotal,
        "queries/tasks/tracking/totals/my_spent_by_task.sql",
        viewer.user_id,
        days.from,
        days.to,
        viewer.sees_all,
    )
    .fetch_all(executor)
    .await
}
