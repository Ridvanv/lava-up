//! Reading and creating rows of `epics`.

use sqlx::{PgExecutor, types::Json};
use time::Date;
use uuid::Uuid;

use crate::{epics::model::Epic, pagination::PageRequest, progress::Progress};

pub async fn find(executor: impl PgExecutor<'_>, id: Uuid) -> Result<Option<Epic>, sqlx::Error> {
    sqlx::query_file_as!(Epic, "queries/epics/epics/find.sql", id,)
        .fetch_optional(executor)
        .await
}

/// A group's active (or archived) epics in creation order (UUIDv7 ids),
/// after the cursor. Fetches one extra row so the caller can tell whether
/// another page exists.
pub async fn list(
    executor: impl PgExecutor<'_>,
    group_id: Uuid,
    archived: bool,
    page: PageRequest,
) -> Result<Vec<Epic>, sqlx::Error> {
    sqlx::query_file_as!(
        Epic,
        "queries/epics/epics/list.sql",
        group_id,
        archived,
        page.after,
        page.fetch_limit(),
    )
    .fetch_all(executor)
    .await
}

/// A new row of `epics`.
pub struct NewEpic<'a> {
    pub group_id: Uuid,
    pub name: &'a str,
    pub description: Option<&'a str>,
    pub color: &'a str,
    pub start_date: Option<Date>,
    pub target_date: Option<Date>,
    pub created_by: Uuid,
}

/// Fails with a unique violation ([`super::NAME_UNIQUE_INDEX`]) for a name in use.
pub async fn insert(
    executor: impl PgExecutor<'_>,
    epic: &NewEpic<'_>,
) -> Result<Uuid, sqlx::Error> {
    sqlx::query_file_scalar!(
        "queries/epics/epics/insert.sql",
        epic.group_id,
        epic.name,
        epic.description,
        epic.color,
        epic.start_date,
        epic.target_date,
        epic.created_by,
    )
    .fetch_one(executor)
    .await
}
