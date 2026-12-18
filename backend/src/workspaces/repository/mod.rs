//! SQL for workspaces and their members. No business rules here.
//!
//! Every function takes `impl PgExecutor` so the caller (a service) decides
//! whether it runs on the pool or inside a transaction.

pub mod members;
mod point_scale;
pub mod time_zone;
mod workspaces;

pub use point_scale::{point_scale, set_point_scale};
pub use workspaces::{
    NAME_UNIQUE_INDEX, find, find_for_update, find_visible, insert, list_visible,
    lock_visible_shared, set_archived, update,
};
