//! Cursor-paginated user listing for administration screens.

use sqlx::PgExecutor;

use crate::{
    pagination::PageRequest,
    users::model::{Role, User, UserStatus},
};

#[derive(Debug, Default)]
pub struct UserFilter {
    pub status: Option<UserStatus>,
    pub role: Option<Role>,
}

/// Users in creation order (UUIDv7 ids), after the cursor. Fetches one extra
/// row so the caller can tell whether another page exists.
pub async fn list(
    executor: impl PgExecutor<'_>,
    filter: &UserFilter,
    page: PageRequest,
) -> Result<Vec<User>, sqlx::Error> {
    sqlx::query_file_as!(
        User,
        "queries/users/listing/list.sql",
        page.after,
        filter.status as Option<UserStatus>,
        filter.role as Option<Role>,
        page.fetch_limit(),
    )
    .fetch_all(executor)
    .await
}
