//! Which children each node may hold, and text validation.

use super::*;

pub(super) fn validate_node_children<T: ReadTxn>(
    name: &str,
    txn: &T,
    el: &XmlElementRef,
) -> AppResult<()> {
    let children = el.children(txn).collect::<Vec<_>>();
    match name {
        "paragraph" | "heading" => {
            for c in children {
                match c {
                    XmlOut::Text(_) => {}
                    XmlOut::Element(ref e) if e.tag().as_ref() == "hardBreak" => {}
                    XmlOut::Element(ref e) if is_inline_embed(e.tag().as_ref()) => {
                        validate_inline_embed(txn, e)?
                    }
                    _ => {
                        return Err(AppError::field(
                            "update",
                            format!("{name} has invalid child"),
                        ));
                    }
                }
            }
        }
        "bulletList" => {
            for c in children {
                let XmlOut::Element(e) = c else {
                    return Err(AppError::field(
                        "update",
                        "bulletList child must be listItem",
                    ));
                };
                if e.tag().as_ref() != "listItem" {
                    return Err(AppError::field(
                        "update",
                        "bulletList child must be listItem",
                    ));
                }
            }
        }
        "orderedList" => {
            for c in children {
                let XmlOut::Element(e) = c else {
                    return Err(AppError::field(
                        "update",
                        "orderedList child must be listItem",
                    ));
                };
                if e.tag().as_ref() != "listItem" {
                    return Err(AppError::field(
                        "update",
                        "orderedList child must be listItem",
                    ));
                }
            }
        }
        "taskList" => {
            for c in children {
                let XmlOut::Element(e) = c else {
                    return Err(AppError::field("update", "taskList child must be taskItem"));
                };
                if e.tag().as_ref() != "taskItem" {
                    return Err(AppError::field("update", "taskList child must be taskItem"));
                }
            }
        }
        "table" => {
            for c in children {
                let XmlOut::Element(e) = c else {
                    return Err(AppError::field("update", "table child must be tableRow"));
                };
                if e.tag().as_ref() != "tableRow" {
                    return Err(AppError::field("update", "table child must be tableRow"));
                }
            }
        }
        "tableRow" => {
            for c in children {
                let XmlOut::Element(e) = c else {
                    return Err(AppError::field("update", "tableRow child invalid"));
                };
                if !matches!(e.tag().as_ref(), "tableCell" | "tableHeader") {
                    return Err(AppError::field("update", "tableRow child invalid"));
                }
            }
        }
        _ => {}
    }
    Ok(())
}

pub(super) fn is_inline_embed(name: &str) -> bool {
    matches!(name, "mention" | "taskLink" | "pageLink" | "image" | "file")
}

pub(super) fn validate_inline_embed<T: ReadTxn>(txn: &T, el: &XmlElementRef) -> AppResult<()> {
    if el.children(txn).next().is_some() {
        return Err(AppError::field("update", "inline embed must be leaf"));
    }
    Ok(())
}

pub(super) fn validate_text<T: ReadTxn>(
    txn: &T,
    text: &XmlTextRef,
    texts: &mut usize,
) -> AppResult<()> {
    *texts += 1;
    if *texts > MAX_TEXT_NODES {
        return Err(AppError::field(
            "update",
            "document has too many text nodes",
        ));
    }
    // Validate formatting attributes (marks) on XmlText.
    let attrs: BTreeSet<_> = text.attributes(txn).map(|(k, _)| k.to_string()).collect();
    for key in &attrs {
        if !is_allowed_mark(key) {
            return Err(AppError::field("update", format!("unknown mark: {key}")));
        }
        let allowed = allowed_mark_attrs(key);
        let value = text.get_attribute(txn, key);
        if let Some(Out::Any(Any::Map(map))) = value {
            for attr_key in map.keys() {
                if !allowed.contains(attr_key.as_ref() as &str) {
                    return Err(AppError::field(
                        "update",
                        format!("unknown mark attr: {attr_key}"),
                    ));
                }
            }
            if key == "link" {
                let href = map.get("href").and_then(|v| match v {
                    Any::String(s) => Some(s.to_string()),
                    _ => None,
                });
                validate_href(href.as_deref(), "link", "href")?;
            }
        } else if key == "link" {
            return Err(AppError::field("update", "link mark must have href"));
        }
    }
    // Also reject embedded content in XmlText (we only support plain formatting).
    // Yjs embeds are represented as deltas/inserts; diff in yrs exposes them as chunks.
    // Conservative: disallow any non-string content by checking get_string roundtrip is not enough;
    // instead inspect chunks via diff.
    let diff = text.diff(txn, YChange::identity);
    for d in diff {
        match d.insert {
            Out::Any(Any::String(_)) => {}
            Out::Any(_) => {
                return Err(AppError::field("update", "text embeds are not allowed"));
            }
            _ => {
                return Err(AppError::field("update", "text embeds are not allowed"));
            }
        }
    }
    Ok(())
}
