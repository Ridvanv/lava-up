//! SQL for sprints. No business rules here.
//!
//! Every function takes `impl PgExecutor` so the caller (a service) decides
//! whether it runs on the pool or inside a transaction.

mod changes;
mod completions;
pub mod point_locks;
mod sprints;

pub use changes::{SprintChanges, complete, start, update};
pub use completions::record_completion;
pub use sprints::{NewSprint, find, insert, list};

/// Unique index that keeps sprint names unique within a group (ignoring case).
pub const NAME_UNIQUE_INDEX: &str = "sprints_name_key";
/// Foreign key that only lets members of the sprint's group lead it.
pub const LEAD_GROUP_MEMBER_FOREIGN_KEY: &str = "sprints_lead_fkey";
