//! SQL for `task_checklist_items`. No business rules here.

use sqlx::PgExecutor;
use uuid::Uuid;

use crate::tasks::checklists::model::ChecklistItem;

/// Foreign key that only lets members of the task's group be assigned.
pub const ASSIGNEE_GROUP_MEMBER_FOREIGN_KEY: &str = "task_checklist_items_assignee_fkey";

/// The items of a task's checklists, ordered by checklist, then top-level
/// items by position, each followed by its nested items.
pub async fn list_for_task(
    executor: impl PgExecutor<'_>,
    task_id: Uuid,
) -> Result<Vec<ChecklistItem>, sqlx::Error> {
    sqlx::query_file_as!(
        ChecklistItem,
        "queries/tasks/checklists/items/list_for_task.sql",
        task_id,
    )
    .fetch_all(executor)
    .await
}

pub async fn find(
    executor: impl PgExecutor<'_>,
    id: Uuid,
) -> Result<Option<ChecklistItem>, sqlx::Error> {
    sqlx::query_file_as!(ChecklistItem, "queries/tasks/checklists/items/find.sql", id,)
        .fetch_optional(executor)
        .await
}

pub async fn count_for_task(
    executor: impl PgExecutor<'_>,
    task_id: Uuid,
) -> Result<i64, sqlx::Error> {
    sqlx::query_file_scalar!("queries/tasks/checklists/items/count_for_task.sql", task_id,)
        .fetch_one(executor)
        .await
}

/// A new item, added after its last sibling.
pub struct NewItem<'a> {
    pub checklist_id: Uuid,
    pub task_id: Uuid,
    pub group_id: Uuid,
    pub parent_item_id: Option<Uuid>,
    pub text: &'a str,
    pub assignee_id: Option<Uuid>,
    pub created_by: Option<Uuid>,
}

/// Fails with a foreign-key violation ([`ASSIGNEE_GROUP_MEMBER_FOREIGN_KEY`])
/// if the assignee is not a member of the task's group.
pub async fn insert(
    executor: impl PgExecutor<'_>,
    item: &NewItem<'_>,
) -> Result<Uuid, sqlx::Error> {
    sqlx::query_file_scalar!(
        "queries/tasks/checklists/items/insert.sql",
        item.checklist_id,
        item.task_id,
        item.group_id,
        item.parent_item_id,
        item.text,
        item.assignee_id,
        item.created_by,
    )
    .fetch_one(executor)
    .await
}

/// Item changes; `None` leaves a field unchanged, `assignee_id: Some(None)`
/// clears it. Setting `done` records who and when.
pub struct ItemChanges<'a> {
    pub text: Option<&'a str>,
    pub done: Option<bool>,
    pub assignee_id: Option<Option<Uuid>>,
    pub changed_by: Option<Uuid>,
}

pub async fn update(
    executor: impl PgExecutor<'_>,
    id: Uuid,
    changes: &ItemChanges<'_>,
) -> Result<(), sqlx::Error> {
    sqlx::query_file!(
        "queries/tasks/checklists/items/update.sql",
        id,
        changes.text,
        changes.done,
        changes.changed_by,
        changes.assignee_id.is_some(),
        changes.assignee_id.flatten(),
    )
    .execute(executor)
    .await?;
    Ok(())
}

/// Deletes the item and its nested items.
pub async fn delete(executor: impl PgExecutor<'_>, id: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query_file!("queries/tasks/checklists/items/delete.sql", id)
        .execute(executor)
        .await?;
    Ok(())
}

/// Ids of the items with this parent (`None`: top-level items) in order.
pub async fn sibling_ids(
    executor: impl PgExecutor<'_>,
    checklist_id: Uuid,
    parent_item_id: Option<Uuid>,
) -> Result<Vec<Uuid>, sqlx::Error> {
    sqlx::query_file_scalar!(
        "queries/tasks/checklists/items/sibling_ids.sql",
        checklist_id,
        parent_item_id,
    )
    .fetch_all(executor)
    .await
}

/// Gives the listed siblings positions 1, 2, ... in the order of `ids`.
pub async fn reorder(
    executor: impl PgExecutor<'_>,
    checklist_id: Uuid,
    ids: &[Uuid],
) -> Result<(), sqlx::Error> {
    sqlx::query_file!(
        "queries/tasks/checklists/items/reorder.sql",
        checklist_id,
        ids,
    )
    .execute(executor)
    .await?;
    Ok(())
}
