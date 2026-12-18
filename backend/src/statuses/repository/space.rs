//! A space's statuses across its lists. No business rules here.

use sqlx::PgExecutor;
use uuid::Uuid;

use crate::statuses::model::Status;
#[allow(unused_imports, reason = "named only in a SQL column type override")]
use crate::statuses::model::StatusCategory;

/// Active statuses of the space's visible active lists, list by list in board order.
pub async fn list(
    executor: impl PgExecutor<'_>,
    space_id: Uuid,
    viewer: Uuid,
    sees_all: bool,
) -> Result<Vec<Status>, sqlx::Error> {
    sqlx::query_file_as!(
        Status,
        "queries/statuses/space/list.sql",
        space_id,
        viewer,
        sees_all
    )
    .fetch_all(executor)
    .await
}

/// The space's visible active lists.
pub async fn lists(
    executor: impl PgExecutor<'_>,
    space_id: Uuid,
    viewer: Uuid,
    sees_all: bool,
) -> Result<Vec<Uuid>, sqlx::Error> {
    sqlx::query_file_scalar!(
        "queries/statuses/space/lists.sql",
        space_id,
        viewer,
        sees_all
    )
    .fetch_all(executor)
    .await
}
