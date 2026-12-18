//! Saved dashboard lifecycle, widget writes, layout and edge validation.

mod lifecycle;
mod validation;

use crate::common::client::TestResponse;

#[track_caller]
fn validation(response: &TestResponse, field: &str) {
    response.assert_status(422);
    assert_eq!(response.error_code(), "validation_error");
    assert!(
        response.body["error"]["fields"][field].is_string(),
        "missing field error {field}: {}",
        response.body
    );
}
