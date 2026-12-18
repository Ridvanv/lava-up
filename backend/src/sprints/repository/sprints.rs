//! Reading and creating rows of `sprints`.
//!
//! A sprint is always loaded with its lead's name in the same query, so
//! lists never run a query per sprint.

use sqlx::{PgExecutor, types::Json};
use time::Date;
use uuid::Uuid;

use crate::{
    pagination::PageRequest,
    progress::Progress,
    sprints::model::{PointLock, Sprint, SprintCompletion, SprintLead, SprintStatus},
};

pub async fn find(executor: impl PgExecutor<'_>, id: Uuid) -> Result<Option<Sprint>, sqlx::Error> {
    sqlx::query_file_as!(Sprint, "queries/sprints/sprints/find.sql", id,)
        .fetch_optional(executor)
        .await
}

/// A group's sprints in creation order (UUIDv7 ids), optionally with one
/// status, after the cursor. Fetches one extra row so the caller can tell
/// whether another page exists.
pub async fn list(
    executor: impl PgExecutor<'_>,
    group_id: Uuid,
    status: Option<SprintStatus>,
    page: PageRequest,
) -> Result<Vec<Sprint>, sqlx::Error> {
    sqlx::query_file_as!(
        Sprint,
        "queries/sprints/sprints/list.sql",
        group_id,
        status as Option<SprintStatus>,
        page.after,
        page.fetch_limit(),
    )
    .fetch_all(executor)
    .await
}

/// A new row of `sprints` (always `planned`).
pub struct NewSprint<'a> {
    pub group_id: Uuid,
    pub name: &'a str,
    pub goal: Option<&'a str>,
    pub start_date: Date,
    pub end_date: Date,
    pub lead_id: Uuid,
    pub created_by: Uuid,
}

/// Fails with a unique violation ([`super::NAME_UNIQUE_INDEX`]) for a name
/// in use, or a foreign-key violation ([`super::LEAD_GROUP_MEMBER_FOREIGN_KEY`])
/// if the lead is not a member of the group.
pub async fn insert(
    executor: impl PgExecutor<'_>,
    sprint: &NewSprint<'_>,
) -> Result<Uuid, sqlx::Error> {
    sqlx::query_file_scalar!(
        "queries/sprints/sprints/insert.sql",
        sprint.group_id,
        sprint.name,
        sprint.goal,
        sprint.start_date,
        sprint.end_date,
        sprint.lead_id,
        sprint.created_by,
    )
    .fetch_one(executor)
    .await
}
