//! GFM tables.

use super::*;

pub(super) fn parse_table<'a, I>(events: &mut I) -> Block
where
    I: Iterator<Item = Event<'a>>,
{
    let mut rows = Vec::new();
    let mut in_head = false;
    while let Some(ev) = events.next() {
        match ev {
            Event::End(TagEnd::Table) => break,
            Event::Start(Tag::TableHead) => in_head = true,
            Event::End(TagEnd::TableHead) => in_head = false,
            Event::Start(Tag::TableRow) => rows.push(parse_table_row(events, in_head)),
            _ => {}
        }
    }
    Block {
        id: Uuid::now_v7(),
        block_type: BlockType::Table,
        attrs: BlockAttrs::default(),
        rich_text: Vec::new(),
        children: rows,
    }
}

pub(super) fn parse_table_row<'a, I>(events: &mut I, in_head: bool) -> Block
where
    I: Iterator<Item = Event<'a>>,
{
    let mut cells = Vec::new();
    while let Some(ev) = events.next() {
        match ev {
            Event::End(TagEnd::TableRow) => break,
            Event::Start(Tag::TableCell) => cells.push(Block {
                id: Uuid::now_v7(),
                block_type: BlockType::TableCell,
                attrs: BlockAttrs {
                    header: if in_head { Some(true) } else { None },
                    ..Default::default()
                },
                rich_text: parse_inline(events, TagEnd::TableCell),
                children: Vec::new(),
            }),
            _ => {}
        }
    }
    Block {
        id: Uuid::now_v7(),
        block_type: BlockType::TableRow,
        attrs: BlockAttrs::default(),
        rich_text: Vec::new(),
        children: cells,
    }
}
