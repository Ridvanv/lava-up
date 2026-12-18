//! OpenAPI requires a `description` on every response, and utoipa leaves it
//! out when an annotation gives none. Those get the standard HTTP reason
//! phrase; a description written on the handler is kept.

use utoipa::openapi::{OpenApi, RefOr};

use super::operation_ids::operations;

fn reason(status: &str) -> &'static str {
    match status {
        "200" => "OK",
        "201" => "Created",
        "202" => "Accepted",
        "204" => "No Content",
        "400" => "Bad Request",
        "401" => "Unauthorized",
        "403" => "Forbidden",
        "404" => "Not Found",
        "409" => "Conflict",
        "413" => "Payload Too Large",
        "415" => "Unsupported Media Type",
        "422" => "Unprocessable Content",
        "429" => "Too Many Requests",
        "500" => "Internal Server Error",
        "503" => "Service Unavailable",
        _ => "Response",
    }
}

pub(super) fn describe_responses(document: &mut OpenApi) {
    for (_, operation) in operations(document) {
        for (status, response) in &mut operation.responses.responses {
            if let RefOr::T(response) = response
                && response.description.is_empty()
            {
                response.description = reason(status).to_owned();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use utoipa::openapi::RefOr;

    use super::operations;

    #[test]
    fn every_response_has_a_description() {
        let mut document = crate::http::openapi::document();
        for (path, operation) in operations(&mut document) {
            for (status, response) in &operation.responses.responses {
                if let RefOr::T(response) = response {
                    assert!(!response.description.is_empty(), "{path} {status}");
                }
            }
        }
    }
}
