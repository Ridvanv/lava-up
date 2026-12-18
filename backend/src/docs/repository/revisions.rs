//! SQL for `doc_page_revisions`.

use sqlx::{PgConnection, PgExecutor};
use uuid::Uuid;

use crate::{
    docs::model::{Revision, RevisionRow},
    pagination::PageRequest,
};

pub async fn insert(
    connection: &mut PgConnection,
    page_id: Uuid,
    version: i32,
    title: &str,
    body: &str,
    author: Uuid,
) -> Result<(), sqlx::Error> {
    sqlx::query_file!(
        "queries/docs/revisions/insert.sql",
        page_id,
        version,
        title,
        body,
        author,
    )
    .execute(connection)
    .await?;
    Ok(())
}

/// A page's versions, oldest first, one page after the cursor.
pub async fn list(
    executor: impl PgExecutor<'_>,
    page_id: Uuid,
    page: PageRequest,
) -> Result<Vec<RevisionRow>, sqlx::Error> {
    sqlx::query_file_as!(
        RevisionRow,
        "queries/docs/revisions/list.sql",
        page_id,
        page.after,
        page.fetch_limit(),
    )
    .fetch_all(executor)
    .await
}

pub async fn find(
    executor: impl PgExecutor<'_>,
    page_id: Uuid,
    version: i32,
) -> Result<Option<Revision>, sqlx::Error> {
    let row = sqlx::query_file!("queries/docs/revisions/find.sql", page_id, version,)
        .fetch_optional(executor)
        .await?;
    Ok(row.map(|row| Revision {
        row: RevisionRow {
            id: row.id,
            version: row.version,
            title: row.title,
            author_id: row.author_id,
            author_name: row.author_name,
            created_at: row.created_at,
        },
        body: row.body,
    }))
}
