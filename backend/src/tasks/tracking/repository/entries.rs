//! SQL for `time_entries`.

use sqlx::{PgConnection, PgExecutor};
use uuid::Uuid;

use crate::{
    pagination::PageRequest,
    tasks::tracking::{
        model::{EntryFields, TimeEntry},
        values::DayRange,
    },
    workspaces::model::Viewer,
};

/// What a query selects. Unset fields do not filter.
#[derive(Debug, Clone, Copy, Default)]
pub struct EntryFilter {
    pub entry_id: Option<Uuid>,
    pub task_id: Option<Uuid>,
    pub user_id: Option<Uuid>,
    /// Entries that started on these days, in the workspace time zone.
    pub days: Option<DayRange>,
}

/// Entries in creation order (UUIDv7 ids), one page after the cursor. With a
/// `viewer`, only entries of tasks the viewer can see: admins see all, others
/// need an active workspace and group membership, as for tasks.
pub async fn list(
    executor: impl PgExecutor<'_>,
    viewer: Option<Viewer>,
    filter: EntryFilter,
    page: PageRequest,
) -> Result<Vec<TimeEntry>, sqlx::Error> {
    let (from, to) = filter
        .days
        .map_or((None, None), |days| (Some(days.from), Some(days.to)));
    sqlx::query_file_as!(
        TimeEntry,
        "queries/tasks/tracking/entries/list.sql",
        filter.entry_id,
        filter.task_id,
        filter.user_id,
        from,
        to,
        viewer.is_some(),
        viewer.is_some_and(|viewer| viewer.sees_all),
        viewer.map(|viewer| viewer.user_id),
        page.after,
        page.fetch_limit(),
    )
    .fetch_all(executor)
    .await
}

/// One entry, without a visibility check: callers check the task first.
pub async fn find(
    executor: impl PgExecutor<'_>,
    id: Uuid,
) -> Result<Option<TimeEntry>, sqlx::Error> {
    let one = PageRequest {
        limit: 1,
        after: None,
    };
    let filter = EntryFilter {
        entry_id: Some(id),
        ..EntryFilter::default()
    };
    Ok(list(executor, None, filter, one).await?.into_iter().next())
}

/// Writes an entry with the given start and end (a manual entry, or a
/// timer that is already stopped).
pub async fn insert(
    executor: impl PgExecutor<'_>,
    task_id: Uuid,
    group_id: Uuid,
    user_id: Uuid,
    fields: &EntryFields<'_>,
) -> Result<Uuid, sqlx::Error> {
    sqlx::query_file_scalar!(
        "queries/tasks/tracking/entries/insert.sql",
        task_id,
        group_id,
        user_id,
        fields.started_at,
        fields.ended_at,
        fields.note,
    )
    .fetch_one(executor)
    .await
}

/// Starts a timer: an entry without an end, starting now.
pub async fn insert_running(
    executor: impl PgExecutor<'_>,
    task_id: Uuid,
    group_id: Uuid,
    user_id: Uuid,
    note: Option<&str>,
) -> Result<Uuid, sqlx::Error> {
    sqlx::query_file_scalar!(
        "queries/tasks/tracking/entries/insert_running.sql",
        task_id,
        group_id,
        user_id,
        note,
    )
    .fetch_one(executor)
    .await
}

/// Stops every running timer of the user, now.
pub async fn stop_running(executor: impl PgExecutor<'_>, user_id: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query_file!("queries/tasks/tracking/entries/stop_running.sql", user_id,)
        .execute(executor)
        .await?;
    Ok(())
}

/// Stops one timer, now.
pub async fn stop(executor: impl PgExecutor<'_>, id: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query_file!("queries/tasks/tracking/entries/stop.sql", id,)
        .execute(executor)
        .await?;
    Ok(())
}

pub async fn update(
    executor: impl PgExecutor<'_>,
    id: Uuid,
    fields: &EntryFields<'_>,
) -> Result<(), sqlx::Error> {
    sqlx::query_file!(
        "queries/tasks/tracking/entries/update.sql",
        id,
        fields.started_at,
        fields.ended_at,
        fields.note,
    )
    .execute(executor)
    .await?;
    Ok(())
}

pub async fn delete(executor: impl PgExecutor<'_>, id: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query_file!("queries/tasks/tracking/entries/delete.sql", id)
        .execute(executor)
        .await?;
    Ok(())
}

/// Locks the user's row until the transaction ends. Timer starts and stops
/// take it, so one user's timers change one at a time (the partial unique
/// index allows a single running timer per user).
pub async fn lock_user(connection: &mut PgConnection, user_id: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query_file!("queries/tasks/tracking/entries/lock_user.sql", user_id)
        .fetch_one(connection)
        .await?;
    Ok(())
}
