use uuid::Uuid;

use super::{DEFAULT_LIMIT, MAX_LIMIT, PageRequest, Paginated, decode_cursor, encode_cursor};
use crate::validation::Validator;

#[test]
fn defaults_apply_when_parameters_are_missing() {
    let page = PageRequest::parse(None, None, &mut Validator::default());
    assert_eq!(
        page,
        Some(PageRequest {
            limit: DEFAULT_LIMIT,
            after: None
        })
    );
}

#[test]
fn invalid_limit_and_cursor_are_field_errors() {
    for (limit, cursor) in [
        (Some(0), None),
        (Some(MAX_LIMIT + 1), None),
        (None, Some("not base64!")),
        (None, Some("AAAA")),
    ] {
        let mut validator = Validator::default();
        assert_eq!(PageRequest::parse(limit, cursor, &mut validator), None);
    }
}

#[test]
fn cursor_round_trips() {
    let id = Uuid::now_v7();
    let cursor = encode_cursor(id);
    assert_eq!(decode_cursor(&cursor), Ok(id));
    let page = PageRequest::parse(Some(10), Some(&cursor), &mut Validator::default());
    assert_eq!(page.map(|page| page.after), Some(Some(id)));
}

#[test]
fn next_cursor_points_at_the_last_returned_item_only_when_more_exist() {
    let ids: Vec<Uuid> = (0..3).map(|_| Uuid::now_v7()).collect();
    let request = PageRequest {
        limit: 2,
        after: None,
    };

    let full: Paginated<Uuid> = Paginated::from_rows(ids.clone(), request, |id| *id);
    assert_eq!(full.items, ids[..2]);
    assert_eq!(full.next_cursor, Some(encode_cursor(ids[1])));

    let last: Paginated<Uuid> = Paginated::from_rows(ids[..2].to_vec(), request, |id| *id);
    assert_eq!(last.items.len(), 2);
    assert_eq!(last.next_cursor, None);
}
