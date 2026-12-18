//! SQL for groups and their members. No business rules here.
//!
//! Every function takes `impl PgExecutor` so the caller (a service) decides
//! whether it runs on the pool or inside a transaction.

mod groups;
mod listing;
pub mod members;
pub mod tags;
pub mod teams;

pub use groups::{
    KEY_UNIQUE_INDEX, NAME_UNIQUE_INDEX, find, find_visible, insert, lock_visible, set_archived,
    update,
};
pub use listing::list_visible;
