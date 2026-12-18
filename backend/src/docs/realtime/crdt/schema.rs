//! Any node, mark, or attribute outside this schema is refused before an update
//! is stored. This keeps the CRDT serializable to GFM Markdown and prevents
//! unknown/prosemirror-internal structures from becoming persistent state.

use std::collections::BTreeSet;

pub const ALLOWED_NODES: &[&str] = &[
    "paragraph",
    "heading",
    "bulletList",
    "orderedList",
    "taskList",
    "listItem",
    "taskItem",
    "blockquote",
    "callout",
    "codeBlock",
    "horizontalRule",
    "table",
    "tableRow",
    "tableHeader",
    "tableCell",
    "image",
    "file",
    "mention",
    "taskLink",
    "pageLink",
    "hardBreak",
];

pub fn is_allowed_node(name: &str) -> bool {
    ALLOWED_NODES.contains(&name)
}

pub fn allowed_attrs(node: &str) -> BTreeSet<&'static str> {
    match node {
        "heading" => ["level"].into_iter().collect(),
        "taskItem" => ["checked"].into_iter().collect(),
        "orderedList" => ["start"].into_iter().collect(),
        "codeBlock" => ["language"].into_iter().collect(),
        "callout" => ["kind"].into_iter().collect(),
        "tableHeader" | "tableCell" => ["colspan", "rowspan", "colwidth"].into_iter().collect(),
        "image" => ["src", "alt", "title"].into_iter().collect(),
        "file" => ["src", "name", "size"].into_iter().collect(),
        "mention" => ["id", "label"].into_iter().collect(),
        "taskLink" => ["key", "href"].into_iter().collect(),
        "pageLink" => ["id", "href", "title"].into_iter().collect(),
        "paragraph" | "bulletList" | "taskList" | "listItem" | "blockquote" | "horizontalRule"
        | "table" | "tableRow" | "hardBreak" => BTreeSet::new(),
        _ => BTreeSet::new(),
    }
}

pub const ALLOWED_MARKS: &[&str] = &["bold", "italic", "strike", "code", "link"];

pub fn is_allowed_mark(name: &str) -> bool {
    ALLOWED_MARKS.contains(&name)
}

pub fn allowed_mark_attrs(mark: &str) -> BTreeSet<&'static str> {
    match mark {
        "link" => ["href", "title"].into_iter().collect(),
        "bold" | "italic" | "strike" | "code" => BTreeSet::new(),
        _ => BTreeSet::new(),
    }
}
