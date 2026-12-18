//! SQL for `recurrence_series` and `tasks.series_id`.

use sqlx::{PgConnection, PgExecutor};
use uuid::Uuid;

use crate::tasks::recurrence::{
    model::{Mode, Series, Unit},
    values::Rule,
};

pub async fn find(executor: impl PgExecutor<'_>, id: Uuid) -> Result<Option<Series>, sqlx::Error> {
    sqlx::query_file_as!(Series, "queries/tasks/recurrence/series/find.sql", id,)
        .fetch_optional(executor)
        .await
}

/// The series, locked until the transaction ends.
pub async fn lock(connection: &mut PgConnection, id: Uuid) -> Result<Option<Series>, sqlx::Error> {
    sqlx::query_file_as!(Series, "queries/tasks/recurrence/series/lock.sql", id,)
        .fetch_optional(connection)
        .await
}

/// The series a task belongs to, if any.
pub async fn of_task(
    executor: impl PgExecutor<'_>,
    task_id: Uuid,
) -> Result<Option<Uuid>, sqlx::Error> {
    let row = sqlx::query_file!("queries/tasks/recurrence/series/of_task.sql", task_id)
        .fetch_optional(executor)
        .await?;
    Ok(row.and_then(|row| row.series_id))
}

/// A new series, with `latest_task_id` as its first occurrence.
pub struct NewSeries<'a> {
    pub workspace_id: Uuid,
    pub group_id: Uuid,
    pub latest_task_id: Uuid,
    pub mode: Mode,
    pub rule: &'a Rule,
    pub copy_subtasks: bool,
    pub created_by: Uuid,
}

pub async fn insert(
    connection: &mut PgConnection,
    new: &NewSeries<'_>,
) -> Result<Uuid, sqlx::Error> {
    let weekdays = weekdays_column(new.rule);
    let month_day = new.rule.month_day.map(i16::from);
    sqlx::query_file_scalar!(
        "queries/tasks/recurrence/series/insert.sql",
        new.workspace_id,
        new.group_id,
        new.latest_task_id,
        new.mode as Mode,
        new.rule.unit as Unit,
        new.rule.every,
        weekdays.as_deref(),
        month_day,
        new.rule.ends_on,
        new.rule.max_occurrences,
        new.copy_subtasks,
        new.created_by,
    )
    .fetch_one(connection)
    .await
}

/// Sets a new rule, starts it again if it was stopped, and bumps the schedule
/// version so jobs queued for the old rule do nothing.
pub async fn update_rule(
    executor: impl PgExecutor<'_>,
    id: Uuid,
    mode: Mode,
    rule: &Rule,
    copy_subtasks: bool,
) -> Result<(), sqlx::Error> {
    let weekdays = weekdays_column(rule);
    let month_day = rule.month_day.map(i16::from);
    sqlx::query_file!(
        "queries/tasks/recurrence/series/update_rule.sql",
        id,
        mode as Mode,
        rule.unit as Unit,
        rule.every,
        weekdays.as_deref(),
        month_day,
        rule.ends_on,
        rule.max_occurrences,
        copy_subtasks,
    )
    .execute(executor)
    .await?;
    Ok(())
}

pub async fn attach(
    executor: impl PgExecutor<'_>,
    task_id: Uuid,
    series_id: Uuid,
    occurrence_no: i32,
) -> Result<(), sqlx::Error> {
    sqlx::query_file!(
        "queries/tasks/recurrence/series/attach.sql",
        task_id,
        series_id,
        occurrence_no,
    )
    .execute(executor)
    .await?;
    Ok(())
}

/// Records the newest occurrence of the series.
pub async fn advance(
    executor: impl PgExecutor<'_>,
    id: Uuid,
    latest_task_id: Uuid,
    occurrences: i32,
) -> Result<(), sqlx::Error> {
    sqlx::query_file!(
        "queries/tasks/recurrence/series/advance.sql",
        id,
        latest_task_id,
        occurrences,
    )
    .execute(executor)
    .await?;
    Ok(())
}

/// Stops the series: no occurrence is created until the rule is set again.
pub async fn stop(executor: impl PgExecutor<'_>, id: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query_file!("queries/tasks/recurrence/series/stop.sql", id,)
        .execute(executor)
        .await?;
    Ok(())
}

/// Week rules' weekdays as the `smallint[]` column.
fn weekdays_column(rule: &Rule) -> Option<Vec<i16>> {
    (!rule.weekdays.is_empty()).then(|| rule.weekdays.iter().map(|day| i16::from(*day)).collect())
}
