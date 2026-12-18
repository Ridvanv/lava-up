//! Doc domain types. A doc is a tree of pages; a page's body is Markdown.

use time::OffsetDateTime;
use uuid::Uuid;

/// A doc, in a group or in its workspace.
#[derive(Debug, Clone)]
pub struct Doc {
    pub id: Uuid,
    pub workspace_id: Uuid,
    /// `None` for a workspace doc.
    pub group_id: Option<Uuid>,
    /// The sprint of `group_id` the doc belongs to, if any.
    pub sprint_id: Option<Uuid>,
    /// The folder (project) of a space doc, if any; never set with `group_id`.
    pub folder_id: Option<Uuid>,
    pub name: String,
    pub created_by: Option<Uuid>,
    pub created_at: OffsetDateTime,
    pub updated_at: OffsetDateTime,
    pub archived_at: Option<OffsetDateTime>,
}

impl Doc {
    pub fn is_archived(&self) -> bool {
        self.archived_at.is_some()
    }
}

/// A page with its body.
#[derive(Debug, Clone)]
pub struct Page {
    pub id: Uuid,
    pub doc_id: Uuid,
    pub workspace_id: Uuid,
    pub parent_page_id: Option<Uuid>,
    /// 0 for a top-level page.
    pub depth: i32,
    /// Order among siblings, from 1.
    pub position: i32,
    pub title: String,
    /// Markdown source.
    pub body: String,
    pub plain_text: String,
    pub version: i32,
    pub created_by: Option<Uuid>,
    pub updated_by: Option<Uuid>,
    pub created_at: OffsetDateTime,
    pub updated_at: OffsetDateTime,
    pub archived_at: Option<OffsetDateTime>,
}

impl Page {
    pub fn is_archived(&self) -> bool {
        self.archived_at.is_some()
    }
}

/// A page in a children list: the same fields without the body, which can
/// be long, and how many children it has.
#[derive(Debug, Clone)]
pub struct PageRow {
    pub id: Uuid,
    pub doc_id: Uuid,
    pub parent_page_id: Option<Uuid>,
    pub depth: i32,
    pub position: i32,
    pub title: String,
    pub version: i32,
    pub child_count: i64,
    pub updated_at: OffsetDateTime,
    pub archived_at: Option<OffsetDateTime>,
}

/// One saved version of a page, without its body.
#[derive(Debug, Clone)]
pub struct RevisionRow {
    pub id: Uuid,
    pub version: i32,
    pub title: String,
    pub author_id: Option<Uuid>,
    pub author_name: Option<String>,
    pub created_at: OffsetDateTime,
}

/// One saved version of a page, with its body.
#[derive(Debug, Clone)]
pub struct Revision {
    pub row: RevisionRow,
    pub body: String,
}

/// A page that links to a task, for the task's backlinks.
#[derive(Debug, Clone)]
pub struct Backlink {
    pub page_id: Uuid,
    pub doc_id: Uuid,
    pub title: String,
    pub updated_at: OffsetDateTime,
}
