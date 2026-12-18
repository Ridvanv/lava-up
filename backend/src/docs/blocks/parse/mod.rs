mod inline;

use pulldown_cmark::{CodeBlockKind, Event, HeadingLevel, Options, Parser, Tag, TagEnd};
use uuid::Uuid;

use super::model::{Block, BlockAttrs, BlockType, RichText};
use inline::parse_inline;

mod lists;
use lists::*;

mod tables;
use tables::*;

const OPTIONS: Options = Options::ENABLE_TABLES
    .union(Options::ENABLE_STRIKETHROUGH)
    .union(Options::ENABLE_TASKLISTS);

pub fn parse_markdown(source: &str) -> Vec<Block> {
    let mut p = Parser::new_ext(source, OPTIONS);
    parse_blocks(&mut p, None)
}

fn parse_blocks<'a, I>(events: &mut I, until: Option<TagEnd>) -> Vec<Block>
where
    I: Iterator<Item = Event<'a>>,
{
    let mut blocks = Vec::new();
    while let Some(ev) = events.next() {
        match ev {
            Event::Start(tag) => {
                let end = tag.to_end();
                if Some(end) == until {
                    break;
                }
                if let Some(block) = parse_start(tag, end, events) {
                    blocks.push(block);
                }
            }
            Event::End(end) if Some(end) == until => break,
            Event::Rule => blocks.push(simple(BlockType::Divider)),
            Event::Text(text) if !text.trim().is_empty() => blocks.push(Block {
                id: Uuid::now_v7(),
                block_type: BlockType::Paragraph,
                attrs: BlockAttrs::default(),
                rich_text: vec![RichText::plain(text.into_string())],
                children: Vec::new(),
            }),
            _ => {}
        }
    }
    blocks
}

fn parse_start<'a, I>(tag: Tag<'a>, end: TagEnd, events: &mut I) -> Option<Block>
where
    I: Iterator<Item = Event<'a>>,
{
    match tag {
        Tag::Paragraph => Some(Block {
            id: Uuid::now_v7(),
            block_type: BlockType::Paragraph,
            attrs: BlockAttrs::default(),
            rich_text: parse_inline(events, TagEnd::Paragraph),
            children: Vec::new(),
        }),
        Tag::Heading { level, .. } => Some(Block {
            id: Uuid::now_v7(),
            block_type: BlockType::Heading,
            attrs: BlockAttrs {
                level: Some(heading_level(level)),
                ..Default::default()
            },
            rich_text: parse_inline(events, TagEnd::Heading(level)),
            children: Vec::new(),
        }),
        Tag::BlockQuote(_) => Some(Block {
            id: Uuid::now_v7(),
            block_type: BlockType::Blockquote,
            attrs: BlockAttrs::default(),
            rich_text: Vec::new(),
            children: parse_blocks(events, Some(end)),
        }),
        Tag::CodeBlock(kind) => Some(parse_code(kind, events)),
        Tag::List(start) => Some(parse_list(start, events, end)),
        Tag::Item => Some(parse_list_item(events)),
        Tag::Table(_) => Some(parse_table(events)),
        _ => {
            skip_until(events, end);
            None
        }
    }
}

fn parse_code<'a, I>(kind: CodeBlockKind<'a>, events: &mut I) -> Block
where
    I: Iterator<Item = Event<'a>>,
{
    let language = match kind {
        CodeBlockKind::Fenced(lang) if !lang.is_empty() => Some(lang.to_string()),
        _ => None,
    };
    let mut text = String::new();
    for ev in events.by_ref() {
        match ev {
            Event::End(TagEnd::CodeBlock) => break,
            Event::Text(t) => text.push_str(&t),
            Event::SoftBreak | Event::HardBreak => text.push('\n'),
            _ => {}
        }
    }
    Block {
        id: Uuid::now_v7(),
        block_type: BlockType::CodeBlock,
        attrs: BlockAttrs {
            language,
            ..Default::default()
        },
        rich_text: if text.is_empty() {
            Vec::new()
        } else {
            vec![RichText::plain(text)]
        },
        children: Vec::new(),
    }
}

fn skip_until<'a, I>(events: &mut I, until: TagEnd)
where
    I: Iterator<Item = Event<'a>>,
{
    for ev in events.by_ref() {
        if let Event::End(end) = ev
            && end == until
        {
            break;
        }
    }
}

fn heading_level(level: HeadingLevel) -> u8 {
    match level {
        HeadingLevel::H1 => 1,
        HeadingLevel::H2 => 2,
        HeadingLevel::H3 => 3,
        HeadingLevel::H4 => 4,
        HeadingLevel::H5 => 5,
        HeadingLevel::H6 => 6,
    }
}

fn simple(block_type: BlockType) -> Block {
    Block {
        id: Uuid::now_v7(),
        block_type,
        attrs: BlockAttrs::default(),
        rich_text: Vec::new(),
        children: Vec::new(),
    }
}
