//! SQL for the time estimates of tasks (`tasks.time_estimate_minutes`).

use sqlx::PgExecutor;
use uuid::Uuid;

/// The task's own estimate (`None` when it has none) and the estimates of
/// the task and its subtasks added together.
pub async fn of_task_and_subtasks(
    executor: impl PgExecutor<'_>,
    task_id: Uuid,
) -> Result<(Option<i32>, i64), sqlx::Error> {
    let row = sqlx::query_file!(
        "queries/tasks/tracking/estimates/of_task_and_subtasks.sql",
        task_id,
    )
    .fetch_one(executor)
    .await?;
    Ok((row.own, row.total))
}

pub async fn set(
    executor: impl PgExecutor<'_>,
    task_id: Uuid,
    minutes: Option<i32>,
) -> Result<(), sqlx::Error> {
    sqlx::query_file!("queries/tasks/tracking/estimates/set.sql", task_id, minutes,)
        .execute(executor)
        .await?;
    Ok(())
}

pub async fn set_planned_month(
    executor: impl PgExecutor<'_>,
    task_id: Uuid,
    month: Option<time::Date>,
) -> Result<(), sqlx::Error> {
    sqlx::query_file!(
        "queries/tasks/tracking/estimates/set_planned_month.sql",
        task_id,
        month,
    )
    .execute(executor)
    .await?;
    Ok(())
}
