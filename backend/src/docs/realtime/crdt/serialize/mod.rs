//! Serializes `Y.XmlFragment "content"` to GFM Markdown.

use yrs::{
    Any, GetString, Out, ReadTxn, Text, Xml, XmlElementRef, XmlFragment, XmlFragmentRef, XmlOut,
    XmlTextRef, types::text::YChange,
};

mod blocks;
use blocks::*;

mod table;
use table::*;

pub fn serialize_fragment<T: ReadTxn>(txn: &T, root: &XmlFragmentRef) -> String {
    let mut out = String::new();
    let children: Vec<_> = root.children(txn).collect();
    for (i, child) in children.iter().enumerate() {
        if i > 0 {
            out.push_str("\n\n");
        }
        serialize_node(txn, child.clone(), &mut out, 0);
    }
    if !out.is_empty() {
        out.push('\n');
    }
    out
}

fn serialize_node<T: ReadTxn>(txn: &T, node: XmlOut, out: &mut String, indent: usize) {
    match node {
        XmlOut::Element(el) => serialize_element(txn, &el, out, indent),
        XmlOut::Text(t) => out.push_str(&t.get_string(txn)),
        XmlOut::Fragment(_) => {}
    }
}

fn serialize_element<T: ReadTxn>(txn: &T, el: &XmlElementRef, out: &mut String, indent: usize) {
    let tag = el.tag().to_string();
    let pad = " ".repeat(indent);
    match tag.as_str() {
        "paragraph" => {
            out.push_str(&pad);
            serialize_inline_children(txn, el, out);
        }
        "heading" => {
            let level = attr_i64(txn, el, "level").unwrap_or(1).clamp(1, 4) as usize;
            out.push_str(&"#".repeat(level));
            out.push(' ');
            serialize_inline_children(txn, el, out);
        }
        "blockquote" => serialize_blockquote(txn, el, out, indent),
        "bulletList" => serialize_list(txn, el, out, indent, "bullet"),
        "orderedList" => serialize_list(txn, el, out, indent, "ordered"),
        "taskList" => serialize_list(txn, el, out, indent, "task"),
        "codeBlock" => serialize_code_block(txn, el, out, indent),
        "horizontalRule" => {
            out.push_str(&pad);
            out.push_str("---");
        }
        "table" => serialize_table(txn, el, out),
        "image" => {
            out.push_str(&pad);
            let alt = attr_str(txn, el, "alt").unwrap_or_default();
            let src = attr_str(txn, el, "src").unwrap_or_default();
            out.push_str(&format!("![{}]({})", escape_md(&alt), src));
        }
        "callout" => serialize_callout(txn, el, out, indent),
        _ => serialize_inline_children(txn, el, out),
    }
}

fn serialize_inline_children<T: ReadTxn>(txn: &T, el: &XmlElementRef, out: &mut String) {
    for child in el.children(txn) {
        match child {
            XmlOut::Text(t) => serialize_text(txn, &t, out),
            XmlOut::Element(e) => {
                let tag = e.tag().to_string();
                match tag.as_str() {
                    "hardBreak" => out.push_str("  \n"),
                    "mention" => {
                        let id = attr_str(txn, &e, "id").unwrap_or_default();
                        let label = attr_str(txn, &e, "label").unwrap_or_else(|| id.clone());
                        out.push_str(&format!("[@{}](user:{})", escape_md(&label), id));
                    }
                    "taskLink" => {
                        let key = attr_str(txn, &e, "key").unwrap_or_default();
                        out.push_str(&format!("[{0}](task:{0})", key));
                    }
                    "pageLink" => {
                        let id = attr_str(txn, &e, "id").unwrap_or_default();
                        let title = attr_str(txn, &e, "title").unwrap_or_else(|| id.clone());
                        out.push_str(&format!("[{}](page:{})", escape_md(&title), id));
                    }
                    "image" => {
                        let alt = attr_str(txn, &e, "alt").unwrap_or_default();
                        let src = attr_str(txn, &e, "src").unwrap_or_default();
                        out.push_str(&format!("![{}]({})", escape_md(&alt), src));
                    }
                    "file" => {
                        let name = attr_str(txn, &e, "name").unwrap_or_else(|| "file".into());
                        let src = attr_str(txn, &e, "src").unwrap_or_default();
                        out.push_str(&format!("[{}]({})", escape_md(&name), src));
                    }
                    _ => serialize_inline_children(txn, &e, out),
                }
            }
            XmlOut::Fragment(_) => {}
        }
    }
}

fn serialize_text<T: ReadTxn>(txn: &T, text: &XmlTextRef, out: &mut String) {
    let diff = text.diff(txn, YChange::identity);
    for d in diff {
        let Out::Any(Any::String(s)) = d.insert else {
            continue;
        };
        let mut rendered = escape_md(&s);
        let attrs = d.attributes.map(|a| (*a).clone()).unwrap_or_default();
        let has_code = attrs.contains_key("code");
        if has_code {
            rendered = format!("`{}`", s);
        } else {
            if attrs.contains_key("bold") {
                rendered = format!("**{rendered}**");
            }
            if attrs.contains_key("italic") {
                rendered = format!("*{rendered}*");
            }
            if attrs.contains_key("strike") {
                rendered = format!("~~{rendered}~~");
            }
        }
        if let Some(Any::Map(link)) = attrs.get("link") {
            let href = link
                .get("href")
                .and_then(|v| match v {
                    Any::String(s) => Some(s.to_string()),
                    _ => None,
                })
                .unwrap_or_default();
            rendered = format!("[{rendered}]({href})");
        }
        out.push_str(&rendered);
    }
}

fn attr_str<T: ReadTxn>(txn: &T, el: &XmlElementRef, key: &str) -> Option<String> {
    match el.get_attribute(txn, key)? {
        Out::Any(Any::String(s)) => Some(s.to_string()),
        Out::Any(Any::Number(n)) => Some(n.to_string()),
        Out::Any(Any::Bool(b)) => Some(b.to_string()),
        _ => None,
    }
}
fn attr_i64<T: ReadTxn>(txn: &T, el: &XmlElementRef, key: &str) -> Option<i64> {
    match el.get_attribute(txn, key)? {
        Out::Any(Any::Number(n)) => Some(n.as_i64().unwrap_or(0)),
        Out::Any(Any::String(s)) => s.parse().ok(),
        _ => None,
    }
}
fn attr_bool<T: ReadTxn>(txn: &T, el: &XmlElementRef, key: &str) -> Option<bool> {
    match el.get_attribute(txn, key)? {
        Out::Any(Any::Bool(b)) => Some(b),
        _ => None,
    }
}

fn escape_md(text: &str) -> String {
    text.replace('\\', "\\\\")
        .replace('*', "\\*")
        .replace('_', "\\_")
        .replace('`', "\\`")
}
