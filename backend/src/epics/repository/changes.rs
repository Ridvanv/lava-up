//! Changing rows of `epics`.

use sqlx::PgExecutor;
use time::Date;
use uuid::Uuid;

/// Field changes; `None` leaves a field unchanged, `Some(None)` clears it.
pub struct EpicChanges<'a> {
    pub name: Option<&'a str>,
    pub description: Option<Option<&'a str>>,
    pub color: Option<&'a str>,
    pub start_date: Option<Option<Date>>,
    pub target_date: Option<Option<Date>>,
}

/// Fails with a unique violation ([`super::NAME_UNIQUE_INDEX`]) for a name in use.
pub async fn update(
    executor: impl PgExecutor<'_>,
    id: Uuid,
    changes: &EpicChanges<'_>,
) -> Result<(), sqlx::Error> {
    sqlx::query_file!(
        "queries/epics/changes/update.sql",
        id,
        changes.name,
        changes.description.is_some(),
        changes.description.flatten(),
        changes.color,
        changes.start_date.is_some(),
        changes.start_date.flatten(),
        changes.target_date.is_some(),
        changes.target_date.flatten(),
    )
    .execute(executor)
    .await?;
    Ok(())
}

/// Restoring fails with a unique violation ([`super::NAME_UNIQUE_INDEX`]) if
/// an active epic took the name meanwhile.
pub async fn set_archived(
    executor: impl PgExecutor<'_>,
    id: Uuid,
    archived: bool,
) -> Result<(), sqlx::Error> {
    sqlx::query_file!("queries/epics/changes/set_archived.sql", id, archived,)
        .execute(executor)
        .await?;
    Ok(())
}
