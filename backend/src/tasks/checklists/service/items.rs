//! Checklist items: adding, editing, ticking off, deleting and ordering.

use serde_json::json;
use uuid::Uuid;

use super::{ChecklistService, load_one, lock_checklist};
use crate::{
    db,
    error::{AppError, AppResult},
    tasks::{
        checklists::{
            model::{ChecklistWithItems, MAX_ITEMS_PER_TASK},
            repository::items::{self, ASSIGNEE_GROUP_MEMBER_FOREIGN_KEY, ItemChanges},
            values::ItemText,
        },
        model::{ActivityKind, NewActivity},
        repository::activity,
        service::{TaskEditor, ensure_active, lock_task},
    },
    validation::is_complete_order,
};

const NOT_A_GROUP_MEMBER: &str = "Only members of the task's group can be assigned.";

pub struct NewItem {
    pub text: ItemText,
    /// Nests the item under this top-level item of the same checklist.
    pub parent_item_id: Option<Uuid>,
    pub assignee_id: Option<Uuid>,
}

/// `None` leaves a field unchanged; `assignee_id: Some(None)` clears it.
pub struct UpdateItem {
    pub text: Option<ItemText>,
    pub done: Option<bool>,
    pub assignee_id: Option<Option<Uuid>>,
}

/// Turns a non-member assignee into `409`; other errors pass through.
fn assignee_conflict(error: sqlx::Error) -> AppError {
    if db::is_foreign_key_violation(&error, ASSIGNEE_GROUP_MEMBER_FOREIGN_KEY) {
        AppError::conflict(NOT_A_GROUP_MEMBER)
    } else {
        error.into()
    }
}

impl ChecklistService {
    /// Adds an item after its last sibling (at most 200 items per task).
    pub async fn add_item(
        &self,
        editor: TaskEditor,
        checklist_id: Uuid,
        command: NewItem,
    ) -> AppResult<ChecklistWithItems> {
        let mut transaction = self.db.begin().await?;
        let (task, checklist) = lock_checklist(&mut transaction, editor, checklist_id).await?;
        if let Some(parent_id) = command.parent_item_id {
            let valid_parent = items::find(&mut *transaction, parent_id)
                .await?
                .is_some_and(|parent| {
                    parent.checklist_id == checklist.id && parent.parent_item_id.is_none()
                });
            if !valid_parent {
                return Err(AppError::field(
                    "parent_item_id",
                    "must be a top-level item of the same checklist",
                ));
            }
        }
        if items::count_for_task(&mut *transaction, task.id).await? >= MAX_ITEMS_PER_TASK {
            return Err(AppError::conflict(
                "A task can have at most 200 checklist items.",
            ));
        }
        let new_item = items::NewItem {
            checklist_id,
            task_id: task.id,
            group_id: task.group_id,
            parent_item_id: command.parent_item_id,
            text: command.text.as_str(),
            assignee_id: command.assignee_id,
            created_by: editor.viewer.actor_id(),
        };
        items::insert(&mut *transaction, &new_item)
            .await
            .map_err(assignee_conflict)?;
        let updated = load_one(&mut transaction, checklist_id).await?;
        transaction.commit().await?;
        Ok(updated)
    }

    /// Edits an item. Whoever may edit the task may change anything; the
    /// item's assignee may also change its text and tick it off, but not
    /// reassign it. Ticking off or reopening is recorded as task activity.
    pub async fn update_item(
        &self,
        editor: TaskEditor,
        id: Uuid,
        command: UpdateItem,
    ) -> AppResult<ChecklistWithItems> {
        let mut transaction = self.db.begin().await?;
        let task_id = items::find(&mut *transaction, id)
            .await?
            .ok_or(AppError::NotFound)?
            .task_id;
        let task = lock_task(&mut transaction, editor.viewer, task_id).await?;
        let current = items::find(&mut *transaction, id)
            .await?
            .ok_or(AppError::NotFound)?;
        let own_item = current.assignee_id == Some(editor.viewer.user_id);
        if !(own_item && command.assignee_id.is_none()) {
            editor.ensure_may_edit(&task)?;
        }
        ensure_active(&task)?;

        let changes = ItemChanges {
            text: command.text.as_ref().map(ItemText::as_str),
            done: command.done.filter(|done| *done != current.done),
            assignee_id: command.assignee_id,
            changed_by: editor.viewer.actor_id(),
        };
        items::update(&mut *transaction, id, &changes)
            .await
            .map_err(assignee_conflict)?;
        if let Some(done) = changes.done {
            let kind = if done {
                ActivityKind::ChecklistItemCompleted
            } else {
                ActivityKind::ChecklistItemReopened
            };
            let details = json!({ "checklist_id": current.checklist_id, "item_id": id });
            let entry = NewActivity::new(kind, details).for_actor(editor.viewer);
            activity::record(&mut *transaction, task.id, editor.viewer.actor_id(), &entry).await?;
        }
        let updated = load_one(&mut transaction, current.checklist_id).await?;
        transaction.commit().await?;
        Ok(updated)
    }

    /// Deletes an item with its nested items.
    pub async fn delete_item(&self, editor: TaskEditor, id: Uuid) -> AppResult<ChecklistWithItems> {
        let mut transaction = self.db.begin().await?;
        let checklist_id = items::find(&mut *transaction, id)
            .await?
            .ok_or(AppError::NotFound)?
            .checklist_id;
        lock_checklist(&mut transaction, editor, checklist_id).await?;
        items::delete(&mut *transaction, id).await?;
        let updated = load_one(&mut transaction, checklist_id).await?;
        transaction.commit().await?;
        Ok(updated)
    }

    /// Orders the items with one parent (`None`: the top-level items); `ids`
    /// must name every one of them once (`422` otherwise).
    pub async fn reorder_items(
        &self,
        editor: TaskEditor,
        checklist_id: Uuid,
        parent_item_id: Option<Uuid>,
        ids: &[Uuid],
    ) -> AppResult<ChecklistWithItems> {
        let mut transaction = self.db.begin().await?;
        lock_checklist(&mut transaction, editor, checklist_id).await?;
        let current = items::sibling_ids(&mut *transaction, checklist_id, parent_item_id).await?;
        if !is_complete_order(&current, ids) {
            return Err(AppError::field(
                "item_ids",
                "must list every item with this parent exactly once",
            ));
        }
        items::reorder(&mut *transaction, checklist_id, ids).await?;
        let updated = load_one(&mut transaction, checklist_id).await?;
        transaction.commit().await?;
        Ok(updated)
    }
}
