//! Unique, stable `operationId`s.
//!
//! utoipa uses the handler's function name, and many handlers share one
//! (`get`, `list`, `create`). OpenAPI requires unique ids, and the SDK
//! generator names its methods after them. The rule:
//!
//! - `{tag}_{handler}` when that pair is unique, e.g. `tasks_get`;
//! - otherwise `{tag}_{handler}_{static path segments}`, e.g.
//!   `docs_get_pages_blocks` for `GET /api/v1/pages/{id}/blocks`.
//!
//! Ids only depend on tags, handler names and paths, so they are stable
//! across builds and change only when an endpoint does.

use std::collections::BTreeMap;

use utoipa::{
    Modify,
    openapi::{OpenApi, path::Operation},
};

pub(super) struct UniqueOperationIds;

fn snake(value: &str) -> String {
    value.replace(['-', '.'], "_")
}

pub(super) fn operations(document: &mut OpenApi) -> Vec<(String, &mut Operation)> {
    let mut found = Vec::new();
    for (path, item) in document.paths.paths.iter_mut() {
        for operation in [
            &mut item.get,
            &mut item.put,
            &mut item.post,
            &mut item.delete,
            &mut item.patch,
            &mut item.head,
            &mut item.options,
            &mut item.trace,
        ]
        .into_iter()
        .flatten()
        {
            found.push((path.clone(), operation));
        }
    }
    found
}

fn base_id(operation: &Operation) -> String {
    let tag = operation
        .tags
        .as_ref()
        .and_then(|tags| tags.first())
        .map_or("api", String::as_str);
    let handler = operation.operation_id.as_deref().unwrap_or("operation");
    format!("{}_{}", snake(tag), snake(handler))
}

fn path_suffix(path: &str) -> String {
    path.trim_start_matches("/api/v1/")
        .split('/')
        .filter(|segment| !segment.is_empty() && !segment.starts_with('{'))
        .map(snake)
        .collect::<Vec<_>>()
        .join("_")
}

impl Modify for UniqueOperationIds {
    fn modify(&self, document: &mut OpenApi) {
        let mut operations = operations(document);
        let mut uses: BTreeMap<String, usize> = BTreeMap::new();
        for (_, operation) in &operations {
            *uses.entry(base_id(operation)).or_default() += 1;
        }
        for (path, operation) in &mut operations {
            let base = base_id(operation);
            let id = if uses.get(&base).copied().unwrap_or_default() > 1 {
                format!("{base}_{}", path_suffix(path))
            } else {
                base
            };
            operation.operation_id = Some(id);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::{operations, path_suffix};

    #[test]
    fn path_suffixes_keep_static_segments_only() {
        assert_eq!(
            path_suffix("/api/v1/pages/{id}/revisions/{version}"),
            "pages_revisions"
        );
        assert_eq!(
            path_suffix("/api/v1/checklist-items/{id}"),
            "checklist_items"
        );
    }

    #[test]
    fn every_operation_id_is_unique() {
        let mut document = crate::http::openapi::document();
        let ids: Vec<String> = operations(&mut document)
            .into_iter()
            .map(|(_, operation)| operation.operation_id.clone().unwrap_or_default())
            .collect();
        let unique: BTreeSet<&String> = ids.iter().collect();
        assert_eq!(unique.len(), ids.len());
    }
}
