//! Checklist domain types.

use time::OffsetDateTime;
use uuid::Uuid;

/// Most checklists one task can have.
pub const MAX_CHECKLISTS_PER_TASK: i64 = 20;
/// Most checklist items (all checklists, nested items included) of one task.
pub const MAX_ITEMS_PER_TASK: i64 = 200;

/// A named, ordered list of items inside a task.
#[derive(Debug, Clone)]
pub struct Checklist {
    pub id: Uuid,
    pub task_id: Uuid,
    pub name: String,
    /// Order within the task, 1 first.
    pub position: i32,
    pub created_at: OffsetDateTime,
    pub updated_at: OffsetDateTime,
}

/// One item of a checklist; nested items have a parent item.
#[derive(Debug, Clone)]
pub struct ChecklistItem {
    pub id: Uuid,
    pub checklist_id: Uuid,
    pub task_id: Uuid,
    pub parent_item_id: Option<Uuid>,
    pub text: String,
    pub done: bool,
    pub done_at: Option<OffsetDateTime>,
    pub done_by: Option<Uuid>,
    /// A member of the task's group.
    pub assignee_id: Option<Uuid>,
    /// Order among siblings, 1 first.
    pub position: i32,
    pub created_at: OffsetDateTime,
    pub updated_at: OffsetDateTime,
}

/// A checklist with its items, ordered (top-level items by position, each
/// followed by its nested items).
#[derive(Debug, Clone)]
pub struct ChecklistWithItems {
    pub checklist: Checklist,
    pub items: Vec<ChecklistItem>,
}

/// Groups items (already sorted by checklist, parent, position) under their
/// checklists, in checklist order.
pub fn assemble(checklists: Vec<Checklist>, items: Vec<ChecklistItem>) -> Vec<ChecklistWithItems> {
    let mut assembled: Vec<ChecklistWithItems> = checklists
        .into_iter()
        .map(|checklist| ChecklistWithItems {
            checklist,
            items: Vec::new(),
        })
        .collect();
    for item in items {
        if let Some(owner) = assembled
            .iter_mut()
            .find(|entry| entry.checklist.id == item.checklist_id)
        {
            owner.items.push(item);
        }
    }
    assembled
}
