//! Response fields are always present.
//!
//! utoipa marks `Option<T>` fields as optional, but serde always writes them
//! (as `null` when empty). For schemas that only appear in responses, every
//! property is therefore required, and `Option` only makes it nullable.
//! The exception is a field with `skip_serializing_if`: it must be listed in
//! [`MAY_BE_ABSENT`]. Clients then get
//! `archived_at: string | null` instead of `archived_at?: string | null`.
//!
//! Schemas reachable from a request body or parameter keep their optional
//! fields, because there "absent" is meaningful (PATCH bodies).

use std::collections::BTreeSet;

use serde_json::Value;
use utoipa::openapi::{
    OpenApi, RefOr,
    schema::{ArrayItems, Schema},
};

const PREFIX: &str = "#/components/schemas/";

/// Response fields that serde leaves out (`skip_serializing_if`). Add a
/// `(schema, field)` pair here whenever a response type skips a field.
const MAY_BE_ABSENT: &[(&str, &str)] = &[("ErrorBody", "fields")];

fn collect_refs(value: &Value, found: &mut BTreeSet<String>) {
    match value {
        Value::Object(map) => {
            if let Some(Value::String(reference)) = map.get("$ref")
                && let Some(name) = reference.strip_prefix(PREFIX)
            {
                found.insert(name.to_owned());
            }
            map.values().for_each(|child| collect_refs(child, found));
        }
        Value::Array(items) => items.iter().for_each(|child| collect_refs(child, found)),
        _ => {}
    }
}

/// `roots` plus every schema they reference, transitively.
fn closure(schemas: &serde_json::Map<String, Value>, roots: BTreeSet<String>) -> BTreeSet<String> {
    let mut seen = BTreeSet::new();
    let mut pending: Vec<String> = roots.into_iter().collect();
    while let Some(name) = pending.pop() {
        if seen.insert(name.clone()) {
            let mut next = BTreeSet::new();
            if let Some(schema) = schemas.get(&name) {
                collect_refs(schema, &mut next);
            }
            pending.extend(next.into_iter().filter(|child| !seen.contains(child)));
        }
    }
    seen
}

/// Marks every property of the object schema, and of objects nested in it,
/// as required.
fn require_all(schema: &mut RefOr<Schema>) {
    let RefOr::T(schema) = schema else {
        return;
    };
    match schema {
        Schema::Object(object) => {
            object.required = object.properties.keys().cloned().collect();
            object.properties.values_mut().for_each(require_all);
        }
        Schema::Array(array) => {
            if let ArrayItems::RefOrSchema(items) = &mut array.items {
                require_all(items);
            }
        }
        Schema::AllOf(all) => all.items.iter_mut().for_each(require_all),
        Schema::OneOf(one) => one.items.iter_mut().for_each(require_all),
        Schema::AnyOf(any) => any.items.iter_mut().for_each(require_all),
        _ => {}
    }
}

pub(super) fn require_response_fields(document: &mut OpenApi) {
    let Ok(value) = serde_json::to_value(&*document) else {
        return;
    };
    let (mut request_roots, mut response_roots) = (BTreeSet::new(), BTreeSet::new());
    if let Some(Value::Object(paths)) = value.get("paths") {
        for operation in paths
            .values()
            .filter_map(Value::as_object)
            .flat_map(|item| item.values())
        {
            for key in ["requestBody", "parameters"] {
                if let Some(part) = operation.get(key) {
                    collect_refs(part, &mut request_roots);
                }
            }
            if let Some(part) = operation.get("responses") {
                collect_refs(part, &mut response_roots);
            }
        }
    }
    let Some(Value::Object(schemas)) = value.pointer("/components/schemas") else {
        return;
    };
    let request_side = closure(schemas, request_roots);
    let response_only: Vec<String> = closure(schemas, response_roots)
        .difference(&request_side)
        .cloned()
        .collect();
    if let Some(components) = document.components.as_mut() {
        for name in response_only {
            if let Some(schema) = components.schemas.get_mut(&name) {
                require_all(schema);
                if let RefOr::T(Schema::Object(object)) = schema {
                    object
                        .required
                        .retain(|field| !MAY_BE_ABSENT.contains(&(name.as_str(), field.as_str())));
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn response_only_fields_are_required_and_request_fields_stay_optional() {
        let document = serde_json::to_value(crate::http::openapi::document()).unwrap();
        let schema = |name: &str| document["components"]["schemas"][name].clone();
        let required = |name: &str| {
            schema(name)["required"]
                .as_array()
                .cloned()
                .unwrap_or_default()
        };
        assert!(required("TaskResponse").contains(&"archived_at".into()));
        assert!(!required("UpdateTaskRequest").contains(&"due_date".into()));
        assert!(required("ErrorBody").contains(&"code".into()));
        assert!(!required("ErrorBody").contains(&"fields".into()));
    }
}
