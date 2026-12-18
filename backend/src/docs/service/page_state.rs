//! Shared page steps: locking a live page for a change, saving its content
//! (checked, versioned and recorded), checking a parent, and reloading a page.

use sqlx::PgConnection;
use uuid::Uuid;

use super::{content, lock_writable_doc};
use crate::{
    docs::{
        model::{Doc, Page},
        repository::{self, links, revisions},
        values::DEPTH_LIMIT,
    },
    error::{AppError, AppResult},
    workspaces::model::Viewer,
};

/// Locks the page's doc scope, the doc and the page, for a change. `409` if
/// the page is archived.
pub(super) async fn lock_live_page(
    service: &super::DocService,
    connection: &mut PgConnection,
    viewer: Viewer,
    id: Uuid,
) -> AppResult<(Doc, Page)> {
    let found = repository::pages::find(&mut *connection, id)
        .await?
        .ok_or(AppError::NotFound)?;
    let doc = lock_writable_doc(service, connection, viewer, found.doc_id).await?;
    let page = repository::pages::lock(connection, id)
        .await?
        .ok_or(AppError::NotFound)?;
    if page.is_archived() {
        return Err(AppError::conflict(
            "Archived pages are read-only. Restore the page first.",
        ));
    }
    Ok((doc, page))
}

/// Writes a page's new title and body, with its links and revision. Returns
/// newly mentioned user IDs (not previously mentioned on this page).
pub(super) async fn save(
    connection: &mut PgConnection,
    viewer: Viewer,
    doc: &Doc,
    current: &Page,
    title: &str,
    body: &str,
) -> AppResult<(Page, Vec<Uuid>)> {
    if title == current.title && body == current.body {
        return Ok((current.clone(), Vec::new()));
    }
    let body_changed = body != current.body;
    let (plain_text, task_ids, user_ids, page_ids) = if body_changed {
        let checked =
            content::check_body(connection, viewer, doc.workspace_id, current.id, body).await?;
        (
            checked.plain_text,
            Some(checked.task_ids),
            Some(checked.user_ids),
            Some(checked.page_ids),
        )
    } else {
        (current.plain_text.clone(), None, None, None)
    };
    let version = repository::pages::update_content(
        &mut *connection,
        current.id,
        title,
        body,
        &plain_text,
        viewer.user_id,
    )
    .await?;
    revisions::insert(
        &mut *connection,
        current.id,
        version,
        title,
        body,
        viewer.user_id,
    )
    .await?;
    if let Some(task_ids) = task_ids {
        links::replace(&mut *connection, current.id, doc.workspace_id, &task_ids).await?;
        crate::docs::blocks::snapshot::delete(&mut *connection, current.id).await?;
    }
    let mut newly_mentioned = Vec::new();
    if let Some(user_ids) = user_ids {
        let old = repository::user_links::list(&mut *connection, current.id).await?;
        newly_mentioned = user_ids
            .iter()
            .copied()
            .filter(|id| !old.contains(id))
            .collect();
        repository::user_links::replace(&mut *connection, current.id, doc.workspace_id, &user_ids)
            .await?;
    }
    if let Some(page_ids) = page_ids {
        repository::page_links::replace(&mut *connection, current.id, doc.workspace_id, &page_ids)
            .await?;
    }
    let page = reload(connection, current.id).await?;
    Ok((page, newly_mentioned))
}

/// The parent must be a live page of the doc (`422` otherwise), and nesting
/// under it must stay within the depth limit (`422` otherwise).
pub(super) async fn check_parent(
    connection: &mut PgConnection,
    doc: &Doc,
    parent_id: Uuid,
) -> AppResult<Page> {
    let parent = repository::pages::find(&mut *connection, parent_id)
        .await?
        .filter(|parent| parent.doc_id == doc.id)
        .ok_or_else(|| AppError::field("parent_page_id", "must be a page of this doc"))?;
    if parent.is_archived() {
        return Err(AppError::conflict(
            "Archived pages cannot get children. Restore the page first.",
        ));
    }
    if parent.depth >= DEPTH_LIMIT {
        return Err(AppError::field(
            "parent_page_id",
            "would nest pages deeper than five levels",
        ));
    }
    Ok(parent)
}

pub(super) async fn reload(connection: &mut PgConnection, id: Uuid) -> AppResult<Page> {
    repository::pages::find(connection, id)
        .await?
        .ok_or(AppError::NotFound)
}
