//! SQL for tasks, their assignees, tags, order and activity. No business
//! rules here.
//!
//! Every function takes `impl PgExecutor` so the caller (a service) decides
//! whether it runs on the pool or inside a transaction.

pub mod activity;
pub mod board;
mod changes;
pub mod listing;
pub mod order;
pub mod people;
pub mod planning;
mod tasks;
pub mod watchers;

pub use changes::{
    FieldChanges, archive, delete, has_archived_ancestor, is_in_subtree, restore, set_parent,
    update,
};
pub use tasks::{
    NewTask, find, find_by_key, find_many, find_many_with_visibility, find_with_visibility,
    group_of, insert, next_number,
};
