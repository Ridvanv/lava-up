//! Query parameters of the docs list endpoints.

use serde::Deserialize;
use utoipa::IntoParams;
use uuid::Uuid;

/// The docs of a workspace that the caller can see.
#[derive(Deserialize, IntoParams)]
#[serde(deny_unknown_fields)]
#[into_params(parameter_in = Query)]
pub struct DocsQuery {
    /// Only the docs of this group.
    pub group_id: Option<Uuid>,
    /// Only the docs of this sprint.
    pub sprint_id: Option<Uuid>,
    /// Only the docs of this folder.
    pub folder_id: Option<Uuid>,
    /// Page size, 1 to 100, default 50.
    pub limit: Option<i64>,
    /// `next_cursor` from the previous page.
    pub cursor: Option<String>,
}

/// The children of a page (or the top level of a doc), ordered by position.
#[derive(Deserialize, IntoParams)]
#[serde(deny_unknown_fields)]
#[into_params(parameter_in = Query)]
pub struct PagesQuery {
    /// The parent page; leave out for the top level.
    pub parent_page_id: Option<Uuid>,
    /// `true` lists the archived pages instead of the live ones.
    pub archived: Option<bool>,
    /// Page size, 1 to 100, default 50.
    pub limit: Option<i64>,
    /// `next_cursor` from the previous page.
    pub cursor: Option<String>,
}

/// The pages that link to a task.
#[derive(Deserialize, IntoParams)]
#[serde(deny_unknown_fields)]
#[into_params(parameter_in = Query)]
pub struct BacklinksQuery {
    /// Page size, 1 to 100, default 50.
    pub limit: Option<i64>,
    /// `next_cursor` from the previous page.
    pub cursor: Option<String>,
}
