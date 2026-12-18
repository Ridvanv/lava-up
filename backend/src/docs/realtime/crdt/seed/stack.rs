//! The element stack: pushing elements, text and marks.

use super::*;

pub(super) fn pop_element(stack: &mut Stack) {
    // Remove text frame inside element if present, then element.
    if matches!(stack.last(), Some(Frame::Text { .. })) {
        stack.pop();
    }
    if matches!(stack.last(), Some(Frame::Element { .. })) {
        stack.pop();
    }
}

pub(super) fn push_element(
    txn: &mut TransactionMut,
    root: &XmlFragmentRef,
    stack: &mut Stack,
    name: &str,
    prelim: XmlElementPrelim,
) {
    let elem = insert_into_parent(txn, root, stack, prelim);
    // detect task list marker conversion by looking up in stack later not needed
    stack.push(Frame::Element {
        name: name.to_string(),
        elem,
    });
}

pub(super) fn push_text_container(
    txn: &mut TransactionMut,
    root: &XmlFragmentRef,
    stack: &mut Stack,
    name: &str,
    prelim: XmlElementPrelim,
) {
    let elem = insert_into_parent(txn, root, stack, prelim);
    let text = elem.insert(txn, 0, XmlTextPrelim::new(""));
    stack.push(Frame::Element {
        name: name.to_string(),
        elem,
    });
    stack.push(Frame::Text { elem: text });
}

pub(super) fn insert_into_parent(
    txn: &mut TransactionMut,
    root: &XmlFragmentRef,
    stack: &[Frame],
    prelim: XmlElementPrelim,
) -> yrs::XmlElementRef {
    for frame in stack.iter().rev() {
        if let Frame::Element { elem, .. } = frame {
            let idx = elem.len(txn);
            return elem.insert(txn, idx, prelim);
        }
    }
    let idx = root.len(txn);
    root.insert(txn, idx, prelim)
}

pub(super) fn push_empty_element(
    txn: &mut TransactionMut,
    root: &XmlFragmentRef,
    stack: &[Frame],
    _name: &str,
    prelim: XmlElementPrelim,
) {
    insert_into_parent(txn, root, stack, prelim);
}

/// Elements whose loose (tight-list, cell) text goes into a paragraph of its own.
const HOLDERS: [&str; 4] = ["listItem", "taskItem", "tableCell", "tableHeader"];
/// Frame name of a paragraph opened for loose text; its Y tag is plain `paragraph`.
const INLINE: &str = "paragraph (inline)";

/// Opens a paragraph for text that arrives straight inside a list item or a table cell.
fn open_inline(txn: &mut TransactionMut, root: &XmlFragmentRef, stack: &mut Stack) {
    if let Some(Frame::Element { name, .. }) = stack.last()
        && HOLDERS.contains(&name.as_str())
    {
        push_text_container(
            txn,
            root,
            stack,
            INLINE,
            XmlElementPrelim::empty("paragraph"),
        );
    }
}

/// Closes the paragraph `open_inline` opened, before a block or the end of its holder.
pub(super) fn close_inline(stack: &mut Stack) {
    let open = matches!(stack.last(), Some(Frame::Text { .. }))
        && matches!(
            stack.iter().rev().nth(1),
            Some(Frame::Element { name, .. }) if name == INLINE
        );
    if open {
        stack.pop();
        stack.pop();
    }
}

/// A list item or cell must hold a block: an empty one gets an empty paragraph.
pub(super) fn fill_empty_holder(txn: &mut TransactionMut, stack: &Stack) {
    if let Some(Frame::Element { name, elem }) = stack.last()
        && HOLDERS.contains(&name.as_str())
        && elem.len(txn) == 0
    {
        elem.insert(txn, 0, XmlElementPrelim::empty("paragraph"));
    }
}

/// Sets an attribute on the innermost open element (numbers and booleans keep their type).
pub(super) fn set_attribute(txn: &mut TransactionMut, stack: &Stack, key: &str, value: Any) {
    let open = stack.iter().rev().find_map(|frame| match frame {
        Frame::Element { elem, .. } => Some(elem.clone()),
        _ => None,
    });
    if let Some(elem) = open {
        elem.insert_attribute(txn, key, value);
    }
}

pub(super) fn current_text(stack: &mut Stack) -> Option<yrs::XmlTextRef> {
    for frame in stack.iter_mut().rev() {
        if let Frame::Text { elem } = frame {
            return Some(elem.clone());
        }
    }
    None
}

pub(super) fn push_text(
    txn: &mut TransactionMut,
    root: &XmlFragmentRef,
    stack: &mut Stack,
    text: &str,
) {
    if let Some((_, alt)) = stack.image.as_mut() {
        alt.push_str(text);
        return;
    }
    open_inline(txn, root, stack);
    let Some(txt) = current_text(stack) else {
        return;
    };
    let idx = txt.len(txn);
    let attrs = current_marks(stack);
    txt.insert_with_attributes(txn, idx, text, attrs);
}

pub(super) fn push_inline_code(
    txn: &mut TransactionMut,
    root: &XmlFragmentRef,
    stack: &mut Stack,
    code: &str,
) {
    if let Some((_, alt)) = stack.image.as_mut() {
        alt.push_str(code);
        return;
    }
    open_inline(txn, root, stack);
    let Some(txt) = current_text(stack) else {
        return;
    };
    let idx = txt.len(txn);
    let mut attrs = current_marks(stack);
    attrs.insert("code".into(), Any::Bool(true));
    txt.insert_with_attributes(txn, idx, code, attrs);
}

pub(super) fn push_hard_break(txn: &mut TransactionMut, root: &XmlFragmentRef, stack: &mut Stack) {
    push_inline_leaf(txn, root, stack, XmlElementPrelim::empty("hardBreak"));
}

#[derive(Clone)]
pub(super) struct Mark {
    name: String,
    value: Any,
}

pub(super) fn push_mark(stack: &mut Stack, name: &str, value: Any) {
    stack.marks.push(Mark {
        name: name.to_owned(),
        value,
    });
}

pub(super) fn pop_mark(stack: &mut Stack) {
    stack.marks.pop();
}

/// Every inline mark the seed can set. An insert lists them all, with `Null`
/// for the inactive ones: yrs (like Yjs) otherwise lets new text inherit the
/// marks of the text before it, so `**bold** plain` would seed as all bold.
const MARK_NAMES: [&str; 5] = ["bold", "italic", "strike", "code", "link"];

pub(super) fn current_marks(stack: &Stack) -> std::collections::HashMap<Arc<str>, Any> {
    let mut attrs: std::collections::HashMap<Arc<str>, Any> = MARK_NAMES
        .iter()
        .map(|name| (Arc::from(*name), Any::Null))
        .collect();
    for mark in &stack.marks {
        attrs.insert(Arc::from(mark.name.as_str()), mark.value.clone());
    }
    attrs
}

/// Closes an image: the collected text becomes its `alt` attribute, so the
/// image stays a leaf node as the validator requires.
pub(super) fn finalize_image(txn: &mut TransactionMut, stack: &mut Stack) {
    if let Some((image, alt)) = stack.image.take()
        && !alt.is_empty()
    {
        image.insert_attribute(txn, "alt", alt);
    }
}

/// Inserts a leaf element (image, hard break) at the end of the enclosing
/// block and continues that block's text in a fresh `XmlText` after it, so
/// inline order is kept (`a ![x](y) b` stays text, image, text).
pub(super) fn push_inline_leaf(
    txn: &mut TransactionMut,
    root: &XmlFragmentRef,
    stack: &mut Stack,
    prelim: XmlElementPrelim,
) -> yrs::XmlElementRef {
    open_inline(txn, root, stack);
    let leaf = insert_into_parent(txn, root, stack, prelim);
    let parent = match (stack.last(), stack.iter().rev().nth(1)) {
        (Some(Frame::Text { .. }), Some(Frame::Element { elem, .. })) => Some(elem.clone()),
        _ => None,
    };
    if let Some(parent) = parent {
        let index = parent.len(txn);
        let continued = parent.insert(txn, index, XmlTextPrelim::new(""));
        if let Some(Frame::Text { elem }) = stack.last_mut() {
            *elem = continued;
        }
    }
    leaf
}
