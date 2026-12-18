//! Validation runs after a candidate update is applied in memory and before it
//! is written to the append log. Refused updates never touch stored state.

use std::collections::BTreeSet;

use yrs::{
    Any, Out, ReadTxn, Text, Xml, XmlElementRef, XmlFragment, XmlFragmentRef, XmlOut, XmlTextRef,
    types::text::YChange,
};

use super::schema::{allowed_attrs, allowed_mark_attrs, is_allowed_mark, is_allowed_node};
use crate::error::{AppError, AppResult};

mod children;
use children::*;

const MAX_NODES: usize = 5_000;
const MAX_TEXT_NODES: usize = 20_000;

pub fn validate_fragment<T: ReadTxn>(txn: &T, root: &XmlFragmentRef) -> AppResult<()> {
    let mut nodes = 0usize;
    let mut text_nodes = 0usize;
    for child in root.children(txn) {
        validate_node(txn, child, &mut nodes, &mut text_nodes)?;
    }
    Ok(())
}

fn validate_node<T: ReadTxn>(
    txn: &T,
    node: XmlOut,
    nodes: &mut usize,
    texts: &mut usize,
) -> AppResult<()> {
    *nodes += 1;
    if *nodes > MAX_NODES {
        return Err(AppError::field("update", "document has too many nodes"));
    }
    match node {
        XmlOut::Element(el) => validate_element(txn, &el, nodes, texts),
        XmlOut::Text(text) => validate_text(txn, &text, texts),
        XmlOut::Fragment(fr) => {
            // Root-like nested fragments are not part of allow-list.
            let _ = fr;
            Err(AppError::field("update", "unknown XML fragment node"))
        }
    }
}

fn validate_element<T: ReadTxn>(
    txn: &T,
    el: &XmlElementRef,
    nodes: &mut usize,
    texts: &mut usize,
) -> AppResult<()> {
    let name = el.tag().to_string();
    if !is_allowed_node(&name) {
        return Err(AppError::field(
            "update",
            format!("unknown node type: {name}"),
        ));
    }
    validate_attrs(txn, el, &name)?;
    for child in el.children(txn) {
        validate_node(txn, child, nodes, texts)?;
    }
    validate_node_children(&name, txn, el)?;
    Ok(())
}

fn validate_attrs<T: ReadTxn>(txn: &T, el: &XmlElementRef, node: &str) -> AppResult<()> {
    let allowed = allowed_attrs(node);
    for (key, value) in el.attributes(txn) {
        if !allowed.contains(key) {
            return Err(AppError::field(
                "update",
                format!("unknown attribute {key} on {node}"),
            ));
        }
        validate_attr_value(node, key, &value)?;
    }
    Ok(())
}

fn validate_attr_value(node: &str, key: &str, value: &Out) -> AppResult<()> {
    match (node, key) {
        ("heading", "level") => match out_i64(value) {
            Some(1..=4) => Ok(()),
            _ => Err(AppError::field("update", "heading level must be 1-4")),
        },
        ("taskItem", "checked") => match value {
            Out::Any(Any::Bool(_)) => Ok(()),
            _ => Err(AppError::field("update", "taskItem.checked must be bool")),
        },
        ("orderedList", "start") => match out_i64(value) {
            Some(n) if (1..=1_000_000).contains(&n) => Ok(()),
            _ => Err(AppError::field("update", "orderedList.start must be >= 1")),
        },
        ("callout", "kind") => match out_str(value).as_deref() {
            Some("note" | "tip" | "important" | "warning" | "caution") => Ok(()),
            _ => Err(AppError::field("update", "invalid callout kind")),
        },
        ("codeBlock", "language") => match out_str(value) {
            Some(s) if s.len() <= 64 => Ok(()),
            None => Ok(()),
            _ => Err(AppError::field("update", "codeBlock.language too long")),
        },
        ("image", "src") | ("file", "src") => validate_href(out_str(value).as_deref(), node, key),
        ("mention", "id") | ("pageLink", "id") => match out_str(value) {
            Some(s) if uuid::Uuid::parse_str(&s).is_ok() => Ok(()),
            _ => Err(AppError::field(
                "update",
                format!("{node}.{key} must be uuid"),
            )),
        },
        ("taskLink", "key") => match out_str(value) {
            Some(s) if crate::tasks::values::parse_task_key(&s).is_some() => Ok(()),
            _ => Err(AppError::field("update", "taskLink.key is invalid")),
        },
        ("image", "alt")
        | ("image", "title")
        | ("file", "name")
        | ("mention", "label")
        | ("pageLink", "href")
        | ("pageLink", "title")
        | ("taskLink", "href") => {
            if out_str(value).map(|s| s.len()).unwrap_or(0) > 2048 {
                return Err(AppError::field("update", "attribute too long"));
            }
            Ok(())
        }
        ("file", "size") => match out_i64(value) {
            Some(n) if n >= 0 => Ok(()),
            None => Ok(()),
            _ => Err(AppError::field("update", "file.size invalid")),
        },
        ("tableHeader" | "tableCell", "colspan" | "rowspan") => match out_i64(value) {
            Some(n) if (1..=100).contains(&n) => Ok(()),
            None => Ok(()),
            _ => Err(AppError::field("update", "table span invalid")),
        },
        ("tableHeader" | "tableCell", "colwidth") => Ok(()),
        _ => Ok(()),
    }
}

fn validate_href(value: Option<&str>, node: &str, key: &str) -> AppResult<()> {
    let Some(href) = value else {
        return Err(AppError::field(
            "update",
            format!("{node}.{key} is required"),
        ));
    };
    let lower = href.to_ascii_lowercase();
    let ok = lower.starts_with("http://")
        || lower.starts_with("https://")
        || lower.starts_with("attachment:")
        || lower.starts_with("task:")
        || lower.starts_with("user:")
        || lower.starts_with("page:")
        || lower.starts_with("mailto:");
    if !ok {
        return Err(AppError::field("update", "disallowed href scheme"));
    }
    if href.len() > 2048 {
        return Err(AppError::field("update", "href too long"));
    }
    Ok(())
}

fn out_str(value: &Out) -> Option<String> {
    match value {
        Out::Any(Any::String(s)) => Some(s.to_string()),
        Out::Any(Any::Number(n)) => Some(n.to_string()),
        _ => None,
    }
}

fn out_i64(value: &Out) -> Option<i64> {
    match value {
        Out::Any(Any::Number(n)) => Some(n.as_i64().unwrap_or(0)),
        Out::Any(Any::String(s)) => s.parse().ok(),
        _ => None,
    }
}
