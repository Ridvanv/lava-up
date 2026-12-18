//! Planner queries.

use sqlx::PgExecutor;
use time::Date;
use uuid::Uuid;

use super::model::{MemberRow, TaskRow, TimeOffKind, TimeOffRow};

pub async fn team(ex: impl PgExecutor<'_>) -> Result<Option<Uuid>, sqlx::Error> {
    sqlx::query_file_scalar!("queries/planner/team.sql")
        .fetch_optional(ex)
        .await
}

pub async fn members(
    ex: impl PgExecutor<'_>,
    team_id: Option<Uuid>,
) -> Result<Vec<MemberRow>, sqlx::Error> {
    sqlx::query_file_as!(MemberRow, "queries/planner/members.sql", team_id)
        .fetch_all(ex)
        .await
}

pub async fn set_capacity(
    ex: impl PgExecutor<'_>,
    team_id: Uuid,
    user_id: Uuid,
    minutes: i32,
    work_days: i16,
) -> Result<(), sqlx::Error> {
    sqlx::query_file!(
        "queries/planner/set_capacity.sql",
        team_id,
        user_id,
        minutes,
        work_days
    )
    .execute(ex)
    .await
    .map(|_| ())
}

pub async fn time_off(
    ex: impl PgExecutor<'_>,
    from: Date,
    to: Date,
) -> Result<Vec<TimeOffRow>, sqlx::Error> {
    sqlx::query_file_as!(TimeOffRow, "queries/planner/time_off.sql", from, to)
        .fetch_all(ex)
        .await
}

#[allow(clippy::too_many_arguments)]
pub async fn insert_time_off(
    ex: impl PgExecutor<'_>,
    user_id: Uuid,
    start: Date,
    end: Date,
    kind: TimeOffKind,
    note: Option<&str>,
    created_by: Uuid,
) -> Result<TimeOffRow, sqlx::Error> {
    sqlx::query_file_as!(
        TimeOffRow,
        "queries/planner/insert_time_off.sql",
        Uuid::now_v7(),
        user_id,
        start,
        end,
        kind as TimeOffKind,
        note,
        created_by
    )
    .fetch_one(ex)
    .await
}

pub async fn time_off_owner(
    ex: impl PgExecutor<'_>,
    id: Uuid,
) -> Result<Option<Uuid>, sqlx::Error> {
    sqlx::query_file_scalar!("queries/planner/find_time_off.sql", id)
        .fetch_optional(ex)
        .await
}

pub async fn delete_time_off(ex: impl PgExecutor<'_>, id: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query_file!("queries/planner/delete_time_off.sql", id)
        .execute(ex)
        .await
        .map(|_| ())
}

pub async fn tasks(
    ex: impl PgExecutor<'_>,
    from: Date,
    to: Date,
    unscheduled: bool,
    sees_all: bool,
    user_id: Uuid,
) -> Result<Vec<TaskRow>, sqlx::Error> {
    sqlx::query_file_as!(
        TaskRow,
        "queries/planner/tasks.sql",
        from,
        to,
        unscheduled,
        sees_all,
        user_id
    )
    .fetch_all(ex)
    .await
}
