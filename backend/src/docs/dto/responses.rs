//! Response bodies of the docs API.

use serde::Serialize;
use time::OffsetDateTime;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::docs::model::{Backlink, Doc, Page, PageRow, Revision, RevisionRow};

#[derive(Serialize, ToSchema)]
pub struct DocResponse {
    pub id: Uuid,
    pub workspace_id: Uuid,
    /// `null` for a workspace doc.
    pub group_id: Option<Uuid>,
    /// The sprint of the group the doc belongs to, if any.
    pub sprint_id: Option<Uuid>,
    /// The folder (project) the doc belongs to, if any. Never set together with `group_id`.
    pub folder_id: Option<Uuid>,
    pub name: String,
    pub created_by: Option<Uuid>,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339")]
    pub updated_at: OffsetDateTime,
    pub archived: bool,
}

impl From<Doc> for DocResponse {
    fn from(doc: Doc) -> Self {
        Self {
            archived: doc.is_archived(),
            id: doc.id,
            workspace_id: doc.workspace_id,
            group_id: doc.group_id,
            sprint_id: doc.sprint_id,
            folder_id: doc.folder_id,
            name: doc.name,
            created_by: doc.created_by,
            created_at: doc.created_at,
            updated_at: doc.updated_at,
        }
    }
}

#[derive(Serialize, ToSchema)]
pub struct PageResponse {
    pub id: Uuid,
    pub doc_id: Uuid,
    pub parent_page_id: Option<Uuid>,
    /// 0 for a top-level page.
    pub depth: i32,
    /// Order among siblings, from 1.
    pub position: i32,
    pub title: String,
    /// Markdown source.
    pub body: String,
    /// Bumped by every change; an edit names the version it started from.
    pub version: i32,
    pub created_by: Option<Uuid>,
    pub updated_by: Option<Uuid>,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339")]
    pub updated_at: OffsetDateTime,
    pub archived: bool,
}

impl From<Page> for PageResponse {
    fn from(page: Page) -> Self {
        Self {
            archived: page.is_archived(),
            id: page.id,
            doc_id: page.doc_id,
            parent_page_id: page.parent_page_id,
            depth: page.depth,
            position: page.position,
            title: page.title,
            body: page.body,
            version: page.version,
            created_by: page.created_by,
            updated_by: page.updated_by,
            created_at: page.created_at,
            updated_at: page.updated_at,
        }
    }
}

/// A page in a children list: no body, and how many children it has.
#[derive(Serialize, ToSchema)]
pub struct PageRowResponse {
    pub id: Uuid,
    pub doc_id: Uuid,
    pub parent_page_id: Option<Uuid>,
    pub depth: i32,
    pub position: i32,
    pub title: String,
    pub version: i32,
    pub child_count: i64,
    #[serde(with = "time::serde::rfc3339")]
    pub updated_at: OffsetDateTime,
    pub archived: bool,
}

impl From<PageRow> for PageRowResponse {
    fn from(row: PageRow) -> Self {
        Self {
            archived: row.archived_at.is_some(),
            id: row.id,
            doc_id: row.doc_id,
            parent_page_id: row.parent_page_id,
            depth: row.depth,
            position: row.position,
            title: row.title,
            version: row.version,
            child_count: row.child_count,
            updated_at: row.updated_at,
        }
    }
}

/// One version of a page, without its body (see `GET /pages/{id}/revisions/{version}`).
#[derive(Serialize, ToSchema)]
pub struct RevisionResponse {
    pub version: i32,
    pub title: String,
    pub author_id: Option<Uuid>,
    pub author_name: Option<String>,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
}

impl From<RevisionRow> for RevisionResponse {
    fn from(row: RevisionRow) -> Self {
        Self {
            version: row.version,
            title: row.title,
            author_id: row.author_id,
            author_name: row.author_name,
            created_at: row.created_at,
        }
    }
}

/// One version of a page, with its body.
#[derive(Serialize, ToSchema)]
pub struct RevisionDetailResponse {
    #[serde(flatten)]
    pub revision: RevisionResponse,
    pub body: String,
}

impl From<Revision> for RevisionDetailResponse {
    fn from(revision: Revision) -> Self {
        Self {
            revision: revision.row.into(),
            body: revision.body,
        }
    }
}

/// A page that links to a task.
#[derive(Serialize, ToSchema)]
pub struct BacklinkResponse {
    pub page_id: Uuid,
    pub doc_id: Uuid,
    pub title: String,
    #[serde(with = "time::serde::rfc3339")]
    pub updated_at: OffsetDateTime,
}

impl From<Backlink> for BacklinkResponse {
    fn from(backlink: Backlink) -> Self {
        Self {
            page_id: backlink.page_id,
            doc_id: backlink.doc_id,
            title: backlink.title,
            updated_at: backlink.updated_at,
        }
    }
}
