//! SQL for search: tasks by text, tasks by exact key, and doc pages by text,
//! each ranked by Postgres full-text search. Each branch uses its own index
//! (the `search_vector` GIN indexes, or the unique (group, number) index for a
//! key), and the visibility of tasks and pages comes from the database functions.

use sqlx::PgExecutor;
use uuid::Uuid;

use crate::pagination::sorted::SortedPageRequest;

/// A match, with the sort value its page cursor is made from (the negated
/// rank in millionths, so better matches sort first).
#[derive(Debug, Clone)]
pub struct HitRow {
    pub kind: String,
    pub id: Uuid,
    pub title: String,
    pub key: Option<String>,
    pub doc_id: Option<Uuid>,
    pub sort_value: i64,
}

/// The task a query names by key (`WEB-142`), if it is one.
pub struct KeyQuery {
    pub group_key: String,
    pub number: i32,
}

pub async fn search(
    executor: impl PgExecutor<'_>,
    workspace_id: Uuid,
    text: &str,
    key: Option<KeyQuery>,
    viewer_id: Uuid,
    sees_all: bool,
    page: SortedPageRequest,
) -> Result<Vec<HitRow>, sqlx::Error> {
    let (after_value, after_id) = page
        .after
        .map_or((None, None), |cursor| (Some(cursor.value), Some(cursor.id)));
    let (key_group, key_number) =
        key.map_or((None, None), |key| (Some(key.group_key), Some(key.number)));
    // A task found both by its words and by its key is one row: UNION removes
    // the duplicate, because both branches compute the same rank for it.
    sqlx::query_file_as!(
        HitRow,
        "queries/search/search.sql",
        workspace_id,
        text,
        sees_all,
        viewer_id,
        after_value,
        after_id,
        key_group,
        key_number,
        page.fetch_limit(),
    )
    .fetch_all(executor)
    .await
}
