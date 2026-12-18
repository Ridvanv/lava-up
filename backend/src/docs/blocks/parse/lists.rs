//! Ordered, bullet and task lists.

use super::*;

pub(super) fn parse_list<'a, I>(start: Option<u64>, events: &mut I, end: TagEnd) -> Block
where
    I: Iterator<Item = Event<'a>>,
{
    let (block_type, attrs) = match start {
        None => (BlockType::BulletList, BlockAttrs::default()),
        Some(1) => (
            BlockType::OrderedList,
            BlockAttrs {
                start: Some(1),
                ..Default::default()
            },
        ),
        Some(n) => (
            BlockType::OrderedList,
            BlockAttrs {
                start: Some(n as u32),
                ..Default::default()
            },
        ),
    };
    let mut children = Vec::new();
    while let Some(ev) = events.next() {
        match ev {
            Event::End(e) if e == end => break,
            Event::Start(Tag::Item) => children.push(parse_list_item(events)),
            _ => {}
        }
    }
    let block_type = if children.iter().any(|c| c.block_type == BlockType::TaskItem) {
        BlockType::TaskList
    } else {
        block_type
    };
    Block {
        id: Uuid::now_v7(),
        block_type,
        attrs,
        rich_text: Vec::new(),
        children,
    }
}

pub(super) fn parse_list_item<'a, I>(events: &mut I) -> Block
where
    I: Iterator<Item = Event<'a>>,
{
    let mut rich_text = Vec::new();
    let mut children = Vec::new();
    let mut checked = None;
    while let Some(ev) = events.next() {
        match ev {
            Event::End(TagEnd::Item) => break,
            Event::TaskListMarker(done) => checked = Some(done),
            Event::Start(Tag::Paragraph) => {
                let mut rt = parse_inline(events, TagEnd::Paragraph);
                if rich_text.is_empty() {
                    rich_text.append(&mut rt);
                } else {
                    rich_text.push(RichText::plain("\n"));
                    rich_text.append(&mut rt);
                }
            }
            Event::Start(tag) => {
                let end = tag.to_end();
                if let Some(block) = parse_start(tag, end, events) {
                    children.push(block);
                }
            }
            Event::Text(t) => rich_text.push(RichText::plain(t.into_string())),
            _ => {}
        }
    }
    let (block_type, attrs) = if let Some(done) = checked {
        (
            BlockType::TaskItem,
            BlockAttrs {
                checked: Some(done),
                ..Default::default()
            },
        )
    } else {
        (BlockType::ListItem, BlockAttrs::default())
    };
    Block {
        id: Uuid::now_v7(),
        block_type,
        attrs,
        rich_text,
        children,
    }
}
