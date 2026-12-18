//! Keyset pagination for lists with a client-chosen sort order.
//!
//! The list is ordered by `(sort value, id)`, where the sort value is an
//! `i64` the module derives from the chosen sort (a position, a day number,
//! a rank). The cursor carries the sort it was made for, the last row's sort
//! value and its id, so the next page continues exactly after that row, and a
//! cursor from one sort is refused for another. Still opaque to clients.

use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use uuid::Uuid;

use super::{Paginated, parse_limit};
use crate::{error::AppResult, validation::Validator};

/// Where the previous page ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SortedCursor {
    pub value: i64,
    pub id: Uuid,
}

/// A validated page request for a sorted list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SortedPageRequest {
    pub limit: i64,
    /// Identifies the sort order; a cursor only works with its own sort.
    pub sort_tag: u8,
    /// Continue after this row; `None` starts from the beginning.
    pub after: Option<SortedCursor>,
}

impl SortedPageRequest {
    /// Validates raw query values, recording field errors in `validator`.
    pub fn parse(
        limit: Option<i64>,
        cursor: Option<&str>,
        sort_tag: u8,
        validator: &mut Validator,
    ) -> Option<Self> {
        let limit = validator.check("limit", parse_limit(limit));
        let after = validator.check(
            "cursor",
            cursor
                .map(|cursor| decode_cursor(cursor, sort_tag))
                .transpose(),
        );
        Some(Self {
            limit: limit?,
            sort_tag,
            after: after?,
        })
    }

    /// Parses the paging parameters into a `422` on error.
    pub fn from_query(limit: Option<i64>, cursor: Option<&str>, sort_tag: u8) -> AppResult<Self> {
        let mut validator = Validator::default();
        Self::parse(limit, cursor, sort_tag, &mut validator).ok_or_else(|| validator.into_error())
    }

    /// Rows to fetch: one more than the page size, to learn whether more exist.
    pub fn fetch_limit(self) -> i64 {
        self.limit + 1
    }
}

const CURSOR_BYTES: usize = 1 + 8 + 16;

fn encode_cursor(sort_tag: u8, cursor: SortedCursor) -> String {
    let mut bytes = Vec::with_capacity(CURSOR_BYTES);
    bytes.push(sort_tag);
    bytes.extend_from_slice(&cursor.value.to_be_bytes());
    bytes.extend_from_slice(cursor.id.as_bytes());
    URL_SAFE_NO_PAD.encode(bytes)
}

fn decode_cursor(cursor: &str, sort_tag: u8) -> Result<SortedCursor, String> {
    let invalid = || "is not a valid cursor for this sort".to_owned();
    let bytes = URL_SAFE_NO_PAD.decode(cursor).map_err(|_| invalid())?;
    let (Some((&tag, rest)), CURSOR_BYTES) = (bytes.split_first(), bytes.len()) else {
        return Err(invalid());
    };
    if tag != sort_tag {
        return Err(invalid());
    }
    let (value, id) = rest.split_at(8);
    let value = i64::from_be_bytes(value.try_into().map_err(|_| invalid())?);
    let id = Uuid::from_slice(id).map_err(|_| invalid())?;
    Ok(SortedCursor { value, id })
}

impl<T> Paginated<T> {
    /// Builds a page from up to `request.fetch_limit()` rows fetched in list
    /// order. `cursor_of` returns the `(sort value, id)` each row is ordered by.
    pub fn from_sorted_rows<R, F>(
        mut rows: Vec<R>,
        request: SortedPageRequest,
        cursor_of: F,
    ) -> Self
    where
        R: Into<T>,
        F: Fn(&R) -> SortedCursor,
    {
        let page_size = usize::try_from(request.limit).unwrap_or(usize::MAX);
        let has_more = rows.len() > page_size;
        rows.truncate(page_size);
        let next_cursor = has_more
            .then(|| {
                rows.last()
                    .map(|row| encode_cursor(request.sort_tag, cursor_of(row)))
            })
            .flatten();
        Self {
            items: rows.into_iter().map(Into::into).collect(),
            next_cursor,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cursors_round_trip_and_only_work_for_their_sort() {
        let cursor = SortedCursor {
            value: -42,
            id: Uuid::now_v7(),
        };
        let encoded = encode_cursor(3, cursor);
        assert_eq!(decode_cursor(&encoded, 3), Ok(cursor));
        assert!(decode_cursor(&encoded, 4).is_err());
        assert!(decode_cursor("AAAA", 3).is_err());
        assert!(decode_cursor("not base64!", 3).is_err());
    }

    #[test]
    fn a_full_page_gets_a_cursor_for_its_last_row() {
        let request = SortedPageRequest::from_query(Some(2), None, 1).unwrap();
        let rows = vec![
            (1_i64, Uuid::now_v7()),
            (2, Uuid::now_v7()),
            (3, Uuid::now_v7()),
        ];
        let page: Paginated<(i64, Uuid)> =
            Paginated::from_sorted_rows(rows.clone(), request, |row| SortedCursor {
                value: row.0,
                id: row.1,
            });
        assert_eq!(page.items.len(), 2);
        let next = page.next_cursor.unwrap();
        let expected = SortedCursor {
            value: 2,
            id: rows[1].1,
        };
        assert_eq!(decode_cursor(&next, 1), Ok(expected));
    }
}
