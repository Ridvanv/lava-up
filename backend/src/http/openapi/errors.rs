//! Error responses in the OpenAPI document.
//!
//! Handlers list the error statuses that are specific to them. This
//! modifier then makes the contract complete in one place, so the clients'
//! generated types cover every error:
//!
//! - every error response gets the `ErrorResponse` body,
//! - authenticated operations get `401`, operations with a JSON body get
//!   `400` (malformed body) and `415` (not JSON), and every operation gets
//!   `500`, unless the handler already describes them.

use utoipa::{
    Modify,
    openapi::{
        Content, OpenApi, Ref, RefOr, Response,
        path::{Operation, PathItem},
    },
};

const ERROR_SCHEMA: &str = "ErrorResponse";
const JSON: &str = "application/json";

pub struct ErrorResponses;

impl Modify for ErrorResponses {
    fn modify(&self, openapi: &mut OpenApi) {
        for path_item in openapi.paths.paths.values_mut() {
            for operation in operations(path_item) {
                complete(operation);
            }
        }
    }
}

fn operations(path_item: &mut PathItem) -> impl Iterator<Item = &mut Operation> {
    [
        &mut path_item.get,
        &mut path_item.put,
        &mut path_item.post,
        &mut path_item.delete,
        &mut path_item.patch,
    ]
    .into_iter()
    .filter_map(Option::as_mut)
}

fn complete(operation: &mut Operation) {
    // `security(())` marks public endpoints; everything else inherits the
    // global session requirement.
    let authenticated = operation.security.is_none();
    let has_body = operation.request_body.is_some();
    let responses = &mut operation.responses.responses;
    let defaults = [
        ("400", has_body, "Malformed request body"),
        (
            "401",
            authenticated,
            "Not logged in, or the session expired",
        ),
        ("415", has_body, "The body is not JSON"),
        ("500", true, "Internal error"),
    ];
    for (status, applies, description) in defaults {
        if applies {
            responses
                .entry(status.to_owned())
                .or_insert_with(|| RefOr::T(Response::new(description)));
        }
    }
    for (status, response) in responses.iter_mut() {
        let is_error = status.starts_with('4') || status.starts_with('5');
        if let (true, RefOr::T(response)) = (is_error, response) {
            response.content.entry(JSON.to_owned()).or_insert_with(|| {
                RefOr::T(Content::new(Some(Ref::from_schema_name(ERROR_SCHEMA))))
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::document;

    #[test]
    fn every_error_response_has_the_error_body() {
        let document = serde_json::to_value(document()).unwrap();
        let paths = document["paths"].as_object().unwrap();
        let mut checked = 0;
        for (path, item) in paths {
            for (method, operation) in item.as_object().unwrap() {
                for (status, response) in operation["responses"].as_object().unwrap() {
                    if status.starts_with('4') || status.starts_with('5') {
                        let schema = &response["content"]["application/json"]["schema"]["$ref"];
                        assert_eq!(
                            schema, "#/components/schemas/ErrorResponse",
                            "{method} {path} {status}"
                        );
                        checked += 1;
                    }
                }
                assert!(operation["responses"]["500"].is_object(), "{method} {path}");
            }
        }
        assert!(checked > 200, "only {checked} error responses checked");
    }

    #[test]
    fn error_codes_are_listed_as_an_enum() {
        let document = serde_json::to_value(document()).unwrap();
        let codes = &document["components"]["schemas"]["ErrorCode"]["enum"];
        let codes: Vec<&str> = codes
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|code| code.as_str())
            .collect();
        assert!(codes.contains(&"validation_error") && codes.contains(&"conflict"));
    }
}
