//! Seeds `Y.XmlFragment "content"` from stored Markdown.

use pulldown_cmark::{CodeBlockKind, Event, HeadingLevel, Options, Parser, Tag, TagEnd};
use std::sync::Arc;
use yrs::{
    Any, Text, TransactionMut, Xml, XmlElementPrelim, XmlFragment, XmlFragmentRef, XmlTextPrelim,
};

use crate::error::{AppError, AppResult};

mod start;
use start::*;

mod stack;
use stack::*;

const OPTIONS: Options = Options::ENABLE_TABLES
    .union(Options::ENABLE_STRIKETHROUGH)
    .union(Options::ENABLE_TASKLISTS);

/// Seeds the same shape the editor (ProseMirror through y-prosemirror) builds, since it deletes
/// nodes that break its schema: list items and table cells hold paragraphs, checklists are
/// `taskList` > `taskItem`, the header row holds `tableHeader` cells, and numbers stay numbers.
pub fn seed_markdown(txn: &mut TransactionMut, root: &XmlFragmentRef, md: &str) -> AppResult<()> {
    let events: Vec<Event<'_>> = Parser::new_ext(md, OPTIONS).collect();
    let mut stack = Stack {
        frames: vec![Frame::Fragment],
        marks: Vec::new(),
        image: None,
        table_head: false,
    };
    for (index, event) in events.iter().enumerate() {
        let rest = events.get(index + 1..).unwrap_or_default();
        handle_event(txn, root, &mut stack, event.clone(), rest)?;
    }
    Ok(())
}

/// The checkbox of the list item whose events follow (`- [x] …`), if it has one.
fn task_marker(rest: &[Event<'_>]) -> Option<bool> {
    rest.iter()
        .take(2)
        .find_map(|event| match event {
            Event::TaskListMarker(checked) => Some(Some(*checked)),
            Event::Start(Tag::Paragraph) => None,
            _ => Some(None),
        })
        .flatten()
}

/// Parser state for one seed: the open containers and the active inline
/// marks. Owned by a single `seed_markdown` call, so nothing carries over
/// between pages (marks used to live in a thread-local and could leak).
struct Stack {
    frames: Vec<Frame>,
    marks: Vec<Mark>,
    /// The open image and the alt text collected so far.
    image: Option<(yrs::XmlElementRef, String)>,
    /// Inside a table's header row: its cells are `tableHeader`.
    table_head: bool,
}

impl std::ops::Deref for Stack {
    type Target = Vec<Frame>;
    fn deref(&self) -> &Vec<Frame> {
        &self.frames
    }
}

impl std::ops::DerefMut for Stack {
    fn deref_mut(&mut self) -> &mut Vec<Frame> {
        &mut self.frames
    }
}

#[derive(Clone)]
enum Frame {
    Fragment,
    Element {
        name: String,
        elem: yrs::XmlElementRef,
    },
    Text {
        elem: yrs::XmlTextRef,
    },
}

fn handle_event(
    txn: &mut TransactionMut,
    root: &XmlFragmentRef,
    stack: &mut Stack,
    event: Event<'_>,
    rest: &[Event<'_>],
) -> AppResult<()> {
    match event {
        Event::Start(tag) => start_tag(txn, root, stack, tag, rest)?,
        Event::End(tag) => end_tag(txn, stack, tag),
        Event::Text(text) => push_text(txn, root, stack, &text),
        Event::Code(code) => push_inline_code(txn, root, stack, &code),
        Event::SoftBreak => push_text(txn, root, stack, " "),
        Event::HardBreak => push_hard_break(txn, root, stack),
        Event::Rule => {
            close_inline(stack);
            push_empty_element(
                txn,
                root,
                stack,
                "horizontalRule",
                XmlElementPrelim::empty("horizontalRule"),
            );
        }
        // Read when the item opens (`task_marker`).
        Event::TaskListMarker(_) => {}
        Event::Html(_) | Event::InlineHtml(_) => {
            return Err(AppError::field(
                "body",
                "raw HTML is not allowed; use Markdown instead",
            ));
        }
        _ => {}
    }
    Ok(())
}

fn end_tag(txn: &mut TransactionMut, stack: &mut Stack, tag: TagEnd) {
    match tag {
        TagEnd::Paragraph
        | TagEnd::Heading(_)
        | TagEnd::BlockQuote(_)
        | TagEnd::List(_)
        | TagEnd::Item
        | TagEnd::CodeBlock
        | TagEnd::Table
        | TagEnd::TableHead
        | TagEnd::TableRow
        | TagEnd::TableCell => {
            close_inline(stack);
            if matches!(tag, TagEnd::Item | TagEnd::TableCell) {
                fill_empty_holder(txn, stack);
            }
            if matches!(tag, TagEnd::TableHead) {
                stack.table_head = false;
            }
            // pop until matching element/text container
            pop_element(stack);
        }
        TagEnd::Emphasis | TagEnd::Strong | TagEnd::Strikethrough | TagEnd::Link => pop_mark(stack),
        TagEnd::Image => finalize_image(txn, stack),
        _ => {}
    }
}
