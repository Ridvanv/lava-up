//! SQL for users and account tokens. No business rules here.
//!
//! Every function takes `impl PgExecutor` so the caller (a service) decides
//! whether it runs on the pool or inside a transaction.

mod credentials;
mod listing;
mod tokens;
mod users;

pub use credentials::{
    LoginCandidate, activate, clear_failed_logins, find_login_candidate, find_password_hash,
    record_failed_login, set_password,
};
pub use listing::{UserFilter, list};
pub use tokens::{consume_token, delete_stale_tokens, delete_tokens_for_user, insert_token};
pub use users::{
    deactivate, find_by_email, find_by_id, find_by_id_for_update, insert_invited,
    lock_active_admins, reactivate, update_role,
};
