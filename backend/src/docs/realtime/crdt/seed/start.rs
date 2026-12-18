//! Opening Markdown tags as fragment elements.

use super::*;

pub(super) fn start_tag(
    txn: &mut TransactionMut,
    root: &XmlFragmentRef,
    stack: &mut Stack,
    tag: Tag<'_>,
    rest: &[Event<'_>],
) -> AppResult<()> {
    // A block inside a list item or cell ends the paragraph its loose text opened.
    if !matches!(
        tag,
        Tag::Emphasis | Tag::Strong | Tag::Strikethrough | Tag::Link { .. } | Tag::Image { .. }
    ) {
        close_inline(stack);
    }
    match tag {
        Tag::Paragraph => push_text_container(
            txn,
            root,
            stack,
            "paragraph",
            XmlElementPrelim::empty("paragraph"),
        ),
        Tag::Heading { level, .. } => {
            push_text_container(
                txn,
                root,
                stack,
                "heading",
                XmlElementPrelim::empty("heading"),
            );
            set_attribute(
                txn,
                stack,
                "level",
                Any::from(i64::from(heading_level(level))),
            );
        }
        Tag::BlockQuote(_) => push_element(
            txn,
            root,
            stack,
            "blockquote",
            XmlElementPrelim::empty("blockquote"),
        ),
        Tag::List(start) => {
            if let Some(n) = start {
                push_element(
                    txn,
                    root,
                    stack,
                    "orderedList",
                    XmlElementPrelim::empty("orderedList"),
                );
                let start = i64::try_from(n).unwrap_or(1).clamp(1, 1_000_000);
                set_attribute(txn, stack, "start", Any::from(start));
            } else {
                // A checklist when its first item has a checkbox.
                let task = matches!(rest.first(), Some(Event::Start(Tag::Item)))
                    && task_marker(rest.get(1..).unwrap_or_default()).is_some();
                let name = if task { "taskList" } else { "bulletList" };
                push_element(txn, root, stack, name, XmlElementPrelim::empty(name));
            }
        }
        Tag::Item => {
            let in_task_list = stack.iter().rev().find_map(|frame| match frame {
                Frame::Element { name, .. } => Some(name == "taskList"),
                _ => None,
            });
            if in_task_list == Some(true) {
                push_element(
                    txn,
                    root,
                    stack,
                    "taskItem",
                    XmlElementPrelim::empty("taskItem"),
                );
                let checked = task_marker(rest).unwrap_or(false);
                set_attribute(txn, stack, "checked", Any::Bool(checked));
            } else {
                push_element(
                    txn,
                    root,
                    stack,
                    "listItem",
                    XmlElementPrelim::empty("listItem"),
                );
            }
        }
        Tag::CodeBlock(kind) => {
            let mut prelim = XmlElementPrelim::empty("codeBlock");
            if let CodeBlockKind::Fenced(lang) = kind {
                let lang = lang.split_whitespace().next().unwrap_or("");
                if !lang.is_empty() {
                    prelim
                        .attributes
                        .insert(Arc::from("language"), lang.to_string());
                }
            }
            push_text_container(txn, root, stack, "codeBlock", prelim);
        }
        Tag::Table(_) => push_element(txn, root, stack, "table", XmlElementPrelim::empty("table")),
        Tag::TableHead => {
            stack.table_head = true;
            push_element(
                txn,
                root,
                stack,
                "tableRow",
                XmlElementPrelim::empty("tableRow"),
            );
        }
        Tag::TableRow => push_element(
            txn,
            root,
            stack,
            "tableRow",
            XmlElementPrelim::empty("tableRow"),
        ),
        Tag::TableCell => {
            let name = if stack.table_head {
                "tableHeader"
            } else {
                "tableCell"
            };
            push_element(txn, root, stack, name, XmlElementPrelim::empty(name));
        }
        Tag::Emphasis => push_mark(stack, "italic", Any::Bool(true)),
        Tag::Strong => push_mark(stack, "bold", Any::Bool(true)),
        Tag::Strikethrough => push_mark(stack, "strike", Any::Bool(true)),
        Tag::Link {
            dest_url, title, ..
        } => {
            let mut attrs = std::collections::HashMap::new();
            attrs.insert("href".to_string(), Any::String(dest_url.to_string().into()));
            if !title.is_empty() {
                attrs.insert("title".to_string(), Any::String(title.to_string().into()));
            }
            push_mark(stack, "link", Any::Map(attrs.into()));
        }
        Tag::Image {
            dest_url, title, ..
        } => {
            let mut prelim = XmlElementPrelim::empty("image");
            prelim
                .attributes
                .insert(Arc::from("src"), dest_url.to_string());
            if !title.is_empty() {
                prelim
                    .attributes
                    .insert(Arc::from("title"), title.to_string());
            }
            let image = push_inline_leaf(txn, root, stack, prelim);
            stack.image = Some((image, String::new()));
        }
        _ => {}
    }
    Ok(())
}

pub(super) fn heading_level(level: HeadingLevel) -> u8 {
    match level {
        HeadingLevel::H1 => 1,
        HeadingLevel::H2 => 2,
        HeadingLevel::H3 => 3,
        HeadingLevel::H4 => 4,
        HeadingLevel::H5 => 5,
        HeadingLevel::H6 => 6,
    }
}
