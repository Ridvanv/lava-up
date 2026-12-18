//! Container blocks: quotes, callouts, lists, code blocks and tables.

use super::*;

pub(super) fn serialize_blockquote<T: ReadTxn>(
    txn: &T,
    el: &XmlElementRef,
    out: &mut String,
    indent: usize,
) {
    let mut inner = String::new();
    let children: Vec<_> = el.children(txn).collect();
    for (i, child) in children.into_iter().enumerate() {
        if i > 0 {
            inner.push_str("\n\n");
        }
        serialize_node(txn, child, &mut inner, 0);
    }
    let pad = " ".repeat(indent);
    for (i, line) in inner.lines().enumerate() {
        if i > 0 {
            out.push('\n');
        }
        out.push_str(&pad);
        out.push_str("> ");
        out.push_str(line);
    }
}

pub(super) fn serialize_callout<T: ReadTxn>(
    txn: &T,
    el: &XmlElementRef,
    out: &mut String,
    indent: usize,
) {
    let kind = attr_str(txn, el, "kind")
        .unwrap_or_else(|| "note".into())
        .to_uppercase();
    let mut inner = String::new();
    let children: Vec<_> = el.children(txn).collect();
    for (i, child) in children.into_iter().enumerate() {
        if i > 0 {
            inner.push_str("\n\n");
        }
        serialize_node(txn, child, &mut inner, 0);
    }
    let pad = " ".repeat(indent);
    let mut lines = inner.lines();
    if let Some(first) = lines.next() {
        out.push_str(&pad);
        out.push_str(&format!("> [!{kind}]"));
        out.push('\n');
        out.push_str(&pad);
        out.push_str("> ");
        out.push_str(first);
        for line in lines {
            out.push('\n');
            out.push_str(&pad);
            out.push_str("> ");
            out.push_str(line);
        }
    } else {
        out.push_str(&pad);
        out.push_str(&format!("> [!{kind}]"));
    }
}

pub(super) fn serialize_list<T: ReadTxn>(
    txn: &T,
    el: &XmlElementRef,
    out: &mut String,
    indent: usize,
    kind: &str,
) {
    let pad = " ".repeat(indent);
    let start = attr_i64(txn, el, "start").unwrap_or(1);
    let mut num = start;
    let children: Vec<_> = el.children(txn).collect();
    for (i, child) in children.into_iter().enumerate() {
        if i > 0 {
            out.push('\n');
        }
        let XmlOut::Element(item) = child else {
            continue;
        };
        let item_tag = item.tag().to_string();
        out.push_str(&pad);
        match kind {
            "ordered" => {
                out.push_str(&format!("{num}. "));
                num += 1;
            }
            "task" => {
                let checked = attr_bool(txn, &item, "checked").unwrap_or(false);
                out.push_str(if checked { "- [x] " } else { "- [ ] " });
            }
            _ => out.push_str("- "),
        }
        // first paragraph/text children inline
        let mut nested = Vec::new();
        let mut first_inline = true;
        for c in item.children(txn) {
            match c {
                XmlOut::Element(ref e)
                    if matches!(e.tag().as_ref(), "paragraph" | "heading") && first_inline =>
                {
                    serialize_inline_children(txn, e, out);
                    first_inline = false;
                }
                XmlOut::Element(ref e)
                    if matches!(
                        e.tag().as_ref(),
                        "bulletList"
                            | "orderedList"
                            | "taskList"
                            | "blockquote"
                            | "codeBlock"
                            | "table"
                            | "callout"
                            | "horizontalRule"
                    ) =>
                {
                    nested.push(c.clone())
                }
                XmlOut::Text(ref t) if first_inline => {
                    serialize_text(txn, t, out);
                    first_inline = false;
                }
                other => nested.push(other),
            }
        }
        drop(item_tag);
        for n in nested {
            out.push('\n');
            serialize_node(txn, n, out, indent + 2);
        }
    }
}

pub(super) fn serialize_code_block<T: ReadTxn>(
    txn: &T,
    el: &XmlElementRef,
    out: &mut String,
    indent: usize,
) {
    let pad = " ".repeat(indent);
    let lang = attr_str(txn, el, "language").unwrap_or_default();
    out.push_str(&pad);
    out.push_str("```");
    out.push_str(&lang);
    out.push('\n');
    for child in el.children(txn) {
        if let XmlOut::Text(t) = child {
            out.push_str(&t.get_string(txn));
        }
    }
    if !out.ends_with('\n') {
        out.push('\n');
    }
    out.push_str(&pad);
    out.push_str("```");
}
