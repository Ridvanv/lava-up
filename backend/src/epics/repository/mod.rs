//! SQL for epics. No business rules here.
//!
//! An epic is always loaded with its progress (task counts per status
//! category) in the same query, so lists never run a query per epic.
//! Every function takes `impl PgExecutor` so the caller (a service) decides
//! whether it runs on the pool or inside a transaction.

mod changes;
mod epics;

pub use changes::{EpicChanges, set_archived, update};
pub use epics::{NewEpic, find, insert, list};

/// Unique index that keeps active epic names unique within a group (ignoring case).
pub const NAME_UNIQUE_INDEX: &str = "epics_active_name_key";
