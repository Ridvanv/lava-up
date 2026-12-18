//! Reading and updating user accounts.

use sqlx::PgExecutor;
use uuid::Uuid;

use crate::users::model::{Role, User, UserStatus};

pub async fn insert_invited(
    executor: impl PgExecutor<'_>,
    email: &str,
    display_name: &str,
    role: Role,
) -> Result<User, sqlx::Error> {
    sqlx::query_file_as!(
        User,
        "queries/users/users/insert_invited.sql",
        email,
        display_name,
        role as Role,
    )
    .fetch_one(executor)
    .await
}

pub async fn find_by_id(
    executor: impl PgExecutor<'_>,
    id: Uuid,
) -> Result<Option<User>, sqlx::Error> {
    sqlx::query_file_as!(User, "queries/users/users/find_by_id.sql", id,)
        .fetch_optional(executor)
        .await
}

/// Like [`find_by_id`], but locks the row until the transaction ends, so
/// concurrent changes to the same user run one after another.
pub async fn find_by_id_for_update(
    executor: impl PgExecutor<'_>,
    id: Uuid,
) -> Result<Option<User>, sqlx::Error> {
    sqlx::query_file_as!(User, "queries/users/users/find_by_id_for_update.sql", id,)
        .fetch_optional(executor)
        .await
}

pub async fn find_by_email(
    executor: impl PgExecutor<'_>,
    email: &str,
) -> Result<Option<User>, sqlx::Error> {
    sqlx::query_file_as!(User, "queries/users/users/find_by_email.sql", email,)
        .fetch_optional(executor)
        .await
}

pub async fn deactivate(
    executor: impl PgExecutor<'_>,
    id: Uuid,
) -> Result<Option<User>, sqlx::Error> {
    sqlx::query_file_as!(User, "queries/users/users/deactivate.sql", id,)
        .fetch_optional(executor)
        .await
}

pub async fn update_role(
    executor: impl PgExecutor<'_>,
    id: Uuid,
    role: Role,
) -> Result<Option<User>, sqlx::Error> {
    sqlx::query_file_as!(
        User,
        "queries/users/users/update_role.sql",
        id,
        role as Role,
    )
    .fetch_optional(executor)
    .await
}

/// Locks every active admin row and returns their ids. Checking the last-admin
/// rule after this lock is race-free: a concurrent demotion or deactivation of
/// another admin waits, then re-checks against the committed state.
pub async fn lock_active_admins(executor: impl PgExecutor<'_>) -> Result<Vec<Uuid>, sqlx::Error> {
    sqlx::query_file_scalar!("queries/users/users/lock_active_admins.sql")
        .fetch_all(executor)
        .await
}

/// Only deactivated users can be reactivated. Users who never set a password
/// go back to `invited`; others become `active`. Lockouts are cleared.
pub async fn reactivate(
    executor: impl PgExecutor<'_>,
    id: Uuid,
) -> Result<Option<User>, sqlx::Error> {
    sqlx::query_file_as!(User, "queries/users/users/reactivate.sql", id,)
        .fetch_optional(executor)
        .await
}
