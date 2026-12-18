//! Copies an occurrence: the top-level task and, when chosen, its subtasks,
//! with their checklists, assignees, tags, custom field values and watchers.
//! Each copy is a fresh row, so nothing of the origin's history is copied.
//!
//! Ids and key numbers are generated first, then every table is filled with
//! one statement that maps old ids to new ids through `unnest` (no per-row
//! queries). Statements run in the caller's transaction.

mod details;

use sqlx::PgConnection;
use uuid::Uuid;

use details::{
    insert_activity, insert_assignees, insert_checklists, insert_field_values, insert_tags,
};

/// What to copy and where.
pub struct OccurrenceCopy {
    pub origin_id: Uuid,
    pub group_id: Uuid,
    pub workspace_id: Uuid,
    pub series_id: Uuid,
    pub occurrence_no: i32,
    /// Added to the origin's start and due dates (in days).
    pub shift_days: i64,
    pub copy_subtasks: bool,
    /// The default status: a copy starts over.
    pub status_id: Uuid,
    /// The position of the new top-level task among its siblings.
    pub position: i64,
}

/// Copies the occurrence and returns the new top-level task's id.
pub async fn copy_occurrence(
    connection: &mut PgConnection,
    copy: &OccurrenceCopy,
) -> Result<Uuid, sqlx::Error> {
    let origins = sqlx::query_file!(
        "queries/tasks/recurrence/copy/copy_occurrence.sql",
        copy.origin_id,
        copy.copy_subtasks,
    )
    .fetch_all(&mut *connection)
    .await?;
    let old_ids: Vec<Uuid> = origins.iter().map(|row| row.id).collect();
    let levels: Vec<i32> = origins.iter().map(|row| row.level).collect();
    let new_ids: Vec<Uuid> = old_ids.iter().map(|_| Uuid::now_v7()).collect();
    let count = i32::try_from(old_ids.len()).unwrap_or(i32::MAX);
    let last_number = reserve_numbers(&mut *connection, copy.group_id, count).await?;
    let numbers: Vec<i32> = (0..count)
        .map(|index| last_number - count + 1 + index)
        .collect();
    let shift = i32::try_from(copy.shift_days).unwrap_or(i32::MAX);
    let tasks = TaskRows {
        old_ids: &old_ids,
        new_ids: &new_ids,
        numbers: &numbers,
        levels: &levels,
    };

    // A parent must exist before its subtasks: the depth trigger cannot see
    // rows inserted by the same statement, so each level is its own statement.
    for level in 0..=levels.iter().copied().max().unwrap_or(0) {
        insert_tasks(&mut *connection, copy, &tasks, level, shift).await?;
    }
    insert_checklists(&mut *connection, copy, &old_ids, &new_ids).await?;
    insert_assignees(&mut *connection, copy, &old_ids, &new_ids).await?;
    insert_tags(&mut *connection, copy, &old_ids, &new_ids).await?;
    insert_field_values(&mut *connection, copy, &old_ids, &new_ids).await?;
    insert_activity(&mut *connection, &old_ids, &new_ids).await?;

    let top = old_ids
        .iter()
        .position(|id| *id == copy.origin_id)
        .and_then(|index| new_ids.get(index).copied());
    top.ok_or(sqlx::Error::RowNotFound)
}

/// Hands out `count` consecutive key numbers of the group and returns the last.
async fn reserve_numbers(
    connection: &mut PgConnection,
    group_id: Uuid,
    count: i32,
) -> Result<i32, sqlx::Error> {
    sqlx::query_file_scalar!(
        "queries/tasks/recurrence/copy/reserve_numbers.sql",
        group_id,
        count,
    )
    .fetch_one(connection)
    .await
}

/// The tasks being copied, as parallel arrays (one entry per task).
struct TaskRows<'a> {
    old_ids: &'a [Uuid],
    new_ids: &'a [Uuid],
    numbers: &'a [i32],
    levels: &'a [i32],
}

/// The tasks of one level of the tree. A subtask follows its new parent's
/// sprint and epic through the database trigger; the top-level copy is planned
/// in the origin's sprint only while that sprint is planned or active.
async fn insert_tasks(
    connection: &mut PgConnection,
    copy: &OccurrenceCopy,
    tasks: &TaskRows<'_>,
    level: i32,
    shift: i32,
) -> Result<(), sqlx::Error> {
    sqlx::query_file!(
        "queries/tasks/recurrence/copy/insert_tasks.sql",
        tasks.old_ids,
        tasks.new_ids,
        tasks.numbers,
        copy.group_id,
        copy.workspace_id,
        copy.status_id,
        shift,
        copy.position,
        copy.series_id,
        copy.occurrence_no,
        tasks.levels,
        level,
    )
    .execute(connection)
    .await?;
    Ok(())
}
