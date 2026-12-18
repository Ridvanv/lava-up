//! Cursor (keyset) pagination for list endpoints.
//!
//! Lists are ordered by `id` (UUIDv7, so creation order) and a page continues
//! strictly after the last id of the previous page. Compared with offset paging
//! this stays fast at any depth, needs no `COUNT(*)`, and never skips or repeats
//! rows when items are added while a client pages through.
//!
//! The cursor is opaque to clients (base64url of the last id), so the ordering
//! can change later without breaking the API. Lists with a client-chosen sort
//! use [`sorted`], whose cursor also carries the sort value.

use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::{error::AppResult, validation::Validator};

pub mod sorted;

pub use sorted::{SortedCursor, SortedPageRequest};

pub const DEFAULT_LIMIT: i64 = 50;
pub const MAX_LIMIT: i64 = 100;

/// A validated page request: at most `limit` items after `after`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PageRequest {
    pub limit: i64,
    /// Continue after this id; `None` starts from the beginning.
    pub after: Option<Uuid>,
}

impl PageRequest {
    /// Validates raw query values, recording field errors in `validator`.
    pub fn parse(
        limit: Option<i64>,
        cursor: Option<&str>,
        validator: &mut Validator,
    ) -> Option<Self> {
        let limit = validator.check("limit", parse_limit(limit));
        let after = validator.check("cursor", cursor.map(decode_cursor).transpose());
        Some(Self {
            limit: limit?,
            after: after?,
        })
    }

    /// Rows to fetch: one more than the page size, to learn whether more exist.
    pub fn fetch_limit(self) -> i64 {
        self.limit + 1
    }
}

/// Query parameters of a list endpoint that has no filters.
#[derive(Deserialize, IntoParams)]
#[serde(deny_unknown_fields)]
#[into_params(parameter_in = Query)]
pub struct PageQuery {
    /// Page size, 1 to 100, default 50.
    pub limit: Option<i64>,
    /// `next_cursor` from the previous page.
    pub cursor: Option<String>,
}

/// Parses the paging parameters of a list endpoint into a `422` on error.
pub fn page(limit: Option<i64>, cursor: Option<&str>) -> AppResult<PageRequest> {
    let mut validator = Validator::default();
    PageRequest::parse(limit, cursor, &mut validator).ok_or_else(|| validator.into_error())
}

fn parse_limit(limit: Option<i64>) -> Result<i64, String> {
    match limit {
        None => Ok(DEFAULT_LIMIT),
        Some(value) if (1..=MAX_LIMIT).contains(&value) => Ok(value),
        Some(_) => Err(format!("must be between 1 and {MAX_LIMIT}")),
    }
}

fn encode_cursor(id: Uuid) -> String {
    URL_SAFE_NO_PAD.encode(id.as_bytes())
}

fn decode_cursor(cursor: &str) -> Result<Uuid, String> {
    let invalid = || "is not a valid cursor".to_owned();
    let bytes = URL_SAFE_NO_PAD.decode(cursor).map_err(|_| invalid())?;
    Uuid::from_slice(&bytes).map_err(|_| invalid())
}

/// One page of results.
#[derive(Serialize, ToSchema)]
pub struct Paginated<T> {
    pub items: Vec<T>,
    /// Pass as `cursor` to get the next page; `null` on the last page.
    pub next_cursor: Option<String>,
}

impl<T> Paginated<T> {
    /// Builds a page from up to `request.fetch_limit()` rows fetched in list order.
    /// `id_of` returns the id each row is ordered by.
    pub fn from_rows<R, F>(mut rows: Vec<R>, request: PageRequest, id_of: F) -> Self
    where
        R: Into<T>,
        F: Fn(&R) -> Uuid,
    {
        let page_size = usize::try_from(request.limit).unwrap_or(usize::MAX);
        let has_more = rows.len() > page_size;
        rows.truncate(page_size);
        let next_cursor = has_more
            .then(|| rows.last().map(|row| encode_cursor(id_of(row))))
            .flatten();
        Self {
            items: rows.into_iter().map(Into::into).collect(),
            next_cursor,
        }
    }
}

#[cfg(test)]
mod tests;
