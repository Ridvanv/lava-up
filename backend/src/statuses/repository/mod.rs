//! SQL for statuses. No business rules here.
//!
//! Every function takes `impl PgExecutor` so the caller (a service) decides
//! whether it runs on the pool or inside a transaction.

pub mod order;
pub mod space;
mod statuses;

pub use statuses::{
    NAME_UNIQUE_INDEX, TASKS_FOREIGN_KEY, count, default_of, delete, find, insert, list,
    set_archived, update,
};
