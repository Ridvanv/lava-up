//! Query and response shapes of search.

use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use super::repository::HitRow;
use crate::{error::AppResult, validation::single_line_text};

const MAX_QUERY_CHARS: usize = 200;

#[derive(Deserialize, IntoParams)]
#[serde(deny_unknown_fields)]
#[into_params(parameter_in = Query)]
pub struct SearchQuery {
    /// The words to find (1 to 200 characters). Quotes and `-` work as in web search.
    #[param(example = "release notes")]
    pub q: String,
    /// Page size, 1 to 100, default 50.
    pub limit: Option<i64>,
    /// `next_cursor` from the previous page.
    pub cursor: Option<String>,
}

impl SearchQuery {
    pub fn text(&self) -> AppResult<String> {
        single_line_text(&self.q, MAX_QUERY_CHARS)
            .map_err(|message| crate::error::AppError::field("q", message))
    }
}

/// A match: a task (with its key) or a doc page (with its doc).
#[derive(Serialize, ToSchema)]
pub struct SearchHitResponse {
    /// `task` or `page`.
    #[schema(example = "page")]
    pub kind: String,
    pub id: Uuid,
    pub title: String,
    /// The task's key, e.g. `WEB-142`; `null` for a page.
    pub key: Option<String>,
    /// The page's doc; `null` for a task.
    pub doc_id: Option<Uuid>,
}

impl From<HitRow> for SearchHitResponse {
    fn from(row: HitRow) -> Self {
        Self {
            kind: row.kind,
            id: row.id,
            title: row.title,
            key: row.key,
            doc_id: row.doc_id,
        }
    }
}
