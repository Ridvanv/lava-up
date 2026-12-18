//! The parts of an occurrence besides its tasks: checklists and their items,
//! assignees, tags, custom field values and the activity that starts each copy's
//! history. Each one maps old task ids to new ones through the same `map` pattern.

use sqlx::PgConnection;
use uuid::Uuid;

use super::OccurrenceCopy;

/// Checklists by position, then their top-level items, then their nested
/// items. Items are reset to not done, and an assignee who left the group is
/// dropped.
pub(super) async fn insert_checklists(
    connection: &mut PgConnection,
    copy: &OccurrenceCopy,
    old_ids: &[Uuid],
    new_ids: &[Uuid],
) -> Result<(), sqlx::Error> {
    sqlx::query_file!(
        "queries/tasks/recurrence/copy/details/insert_checklists_with_task_checklists.sql",
        old_ids,
        new_ids,
    )
    .execute(&mut *connection)
    .await?;
    sqlx::query_file!(
        "queries/tasks/recurrence/copy/details/insert_checklists_with_task_checklist_items.sql",
        old_ids,
        new_ids,
        copy.group_id,
    )
    .execute(&mut *connection)
    .await?;
    sqlx::query_file!(
        "queries/tasks/recurrence/copy/details/insert_checklists_with_task_checklist_items_2.sql",
        old_ids,
        new_ids,
        copy.group_id,
    )
    .execute(connection)
    .await?;
    Ok(())
}

/// Assignees who are still members of the group, and they watch the copy.
pub(super) async fn insert_assignees(
    connection: &mut PgConnection,
    copy: &OccurrenceCopy,
    old_ids: &[Uuid],
    new_ids: &[Uuid],
) -> Result<(), sqlx::Error> {
    sqlx::query_file!(
        "queries/tasks/recurrence/copy/details/insert_assignees_with_task_assignees.sql",
        old_ids,
        new_ids,
        copy.group_id,
    )
    .execute(&mut *connection)
    .await?;
    sqlx::query_file!(
        "queries/tasks/recurrence/copy/details/insert_assignees_with_task_watchers.sql",
        old_ids,
        new_ids,
        copy.group_id,
    )
    .execute(connection)
    .await?;
    Ok(())
}

pub(super) async fn insert_tags(
    connection: &mut PgConnection,
    copy: &OccurrenceCopy,
    old_ids: &[Uuid],
    new_ids: &[Uuid],
) -> Result<(), sqlx::Error> {
    sqlx::query_file!(
        "queries/tasks/recurrence/copy/details/insert_tags.sql",
        old_ids,
        new_ids,
        copy.workspace_id,
    )
    .execute(connection)
    .await?;
    Ok(())
}

/// Custom field values. A user value is kept only for members of the group,
/// as the database requires.
pub(super) async fn insert_field_values(
    connection: &mut PgConnection,
    copy: &OccurrenceCopy,
    old_ids: &[Uuid],
    new_ids: &[Uuid],
) -> Result<(), sqlx::Error> {
    sqlx::query_file!(
        "queries/tasks/recurrence/copy/details/insert_field_values.sql",
        old_ids,
        new_ids,
        copy.group_id,
    )
    .execute(connection)
    .await?;
    Ok(())
}

/// Each copy starts a history of its own, recording where it came from.
pub(super) async fn insert_activity(
    connection: &mut PgConnection,
    old_ids: &[Uuid],
    new_ids: &[Uuid],
) -> Result<(), sqlx::Error> {
    sqlx::query_file!(
        "queries/tasks/recurrence/copy/details/insert_activity.sql",
        old_ids,
        new_ids,
    )
    .execute(connection)
    .await?;
    Ok(())
}
