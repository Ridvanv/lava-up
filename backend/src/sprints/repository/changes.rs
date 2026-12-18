//! Changing rows of `sprints`: details and status transitions.

use sqlx::PgExecutor;
use time::Date;
use uuid::Uuid;

/// Detail changes; `None` leaves a field unchanged, `Some(None)` clears it.
pub struct SprintChanges<'a> {
    pub name: Option<&'a str>,
    pub goal: Option<Option<&'a str>>,
    pub start_date: Option<Date>,
    pub end_date: Option<Date>,
    pub lead_id: Option<Uuid>,
}

/// Fails like [`super::insert`] for a name in use or a lead outside the group.
pub async fn update(
    executor: impl PgExecutor<'_>,
    id: Uuid,
    changes: &SprintChanges<'_>,
) -> Result<(), sqlx::Error> {
    sqlx::query_file!(
        "queries/sprints/changes/update.sql",
        id,
        changes.name,
        changes.goal.is_some(),
        changes.goal.flatten(),
        changes.start_date,
        changes.end_date,
        changes.lead_id,
    )
    .execute(executor)
    .await?;
    Ok(())
}

/// `planned` → `active`. Returns `false` if the sprint was not planned.
pub async fn start(executor: impl PgExecutor<'_>, id: Uuid) -> Result<bool, sqlx::Error> {
    let result = sqlx::query_file!("queries/sprints/changes/start.sql", id,)
        .execute(executor)
        .await?;
    Ok(result.rows_affected() == 1)
}

/// `active` → `completed`. Returns `false` if the sprint was not active.
pub async fn complete(executor: impl PgExecutor<'_>, id: Uuid) -> Result<bool, sqlx::Error> {
    let result = sqlx::query_file!("queries/sprints/changes/complete.sql", id,)
        .execute(executor)
        .await?;
    Ok(result.rows_affected() == 1)
}
