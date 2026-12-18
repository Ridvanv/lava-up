use super::model::{Block, BlockType, RichText, RichTextMark};

mod table;
use table::*;

pub fn render_markdown(blocks: &[Block]) -> String {
    let mut out = String::new();
    for (i, block) in blocks.iter().enumerate() {
        if i > 0 {
            out.push_str("\n\n");
        }
        render_block(block, 0, &mut out);
    }
    if !out.is_empty() {
        out.push('\n');
    }
    out
}

fn render_block(block: &Block, indent: usize, out: &mut String) {
    let pad = " ".repeat(indent);
    match block.block_type {
        BlockType::Paragraph => {
            out.push_str(&pad);
            out.push_str(&render_rich_text(&block.rich_text));
        }
        BlockType::Heading => {
            let level = block.attrs.level.unwrap_or(1).clamp(1, 6) as usize;
            out.push_str(&"#".repeat(level));
            out.push(' ');
            out.push_str(&render_rich_text(&block.rich_text));
        }
        BlockType::Blockquote => {
            let mut inner = String::new();
            for (i, child) in block.children.iter().enumerate() {
                if i > 0 {
                    inner.push_str("\n\n");
                }
                render_block(child, 0, &mut inner);
            }
            if inner.is_empty() {
                inner = render_rich_text(&block.rich_text);
            }
            for (i, line) in inner.lines().enumerate() {
                if i > 0 {
                    out.push('\n');
                }
                out.push_str(&pad);
                out.push_str("> ");
                out.push_str(line);
            }
        }
        BlockType::CodeBlock => {
            out.push_str(&pad);
            out.push_str("```");
            if let Some(lang) = &block.attrs.language {
                out.push_str(lang);
            }
            out.push('\n');
            if let Some(text) = block.rich_text.first() {
                out.push_str(&text.text);
                if !text.text.ends_with('\n') {
                    out.push('\n');
                }
            }
            out.push_str(&pad);
            out.push_str("```");
        }
        BlockType::Divider => {
            out.push_str(&pad);
            out.push_str("---");
        }
        BlockType::BulletList | BlockType::OrderedList | BlockType::TaskList => {
            render_list(block, indent, out);
        }
        BlockType::ListItem | BlockType::TaskItem => {
            out.push_str(&pad);
            out.push_str(&render_rich_text(&block.rich_text));
        }
        BlockType::Table => render_table(block, out),
        BlockType::TableRow | BlockType::TableCell => {
            out.push_str(&render_rich_text(&block.rich_text));
        }
        BlockType::Image => {
            out.push_str(&pad);
            let alt = block.attrs.alt.as_deref().unwrap_or("");
            let url = block.attrs.url.as_deref().unwrap_or("");
            out.push_str(&format!("![{}]({})", escape_md(alt), url));
        }
    }
}

fn render_list(block: &Block, indent: usize, out: &mut String) {
    let mut num = block.attrs.start.unwrap_or(1);
    let pad = " ".repeat(indent);
    for (i, item) in block.children.iter().enumerate() {
        if i > 0 {
            out.push('\n');
        }
        out.push_str(&pad);
        match block.block_type {
            BlockType::OrderedList => {
                out.push_str(&format!("{num}. "));
                num += 1;
            }
            BlockType::TaskList => {
                let checked = item.attrs.checked.unwrap_or(false);
                out.push_str(if checked { "- [x] " } else { "- [ ] " });
            }
            _ => out.push_str("- "),
        }
        // An item whose text sits in a first paragraph child (as editors send it) keeps that text on
        // the marker's line; otherwise the item renders as an empty marker with the text below it.
        let inline_paragraph = item.rich_text.is_empty()
            && item
                .children
                .first()
                .is_some_and(|child| child.block_type == BlockType::Paragraph);
        if inline_paragraph {
            out.push_str(&render_rich_text(&item.children[0].rich_text));
        } else {
            out.push_str(&render_rich_text(&item.rich_text));
        }
        let nested: Vec<_> = item
            .children
            .iter()
            .filter(|c| {
                matches!(
                    c.block_type,
                    BlockType::BulletList | BlockType::OrderedList | BlockType::TaskList
                )
            })
            .collect();
        for child in nested {
            out.push('\n');
            render_list(child, indent + 2, out);
        }
        let other: Vec<_> = item
            .children
            .iter()
            .skip(usize::from(inline_paragraph))
            .filter(|c| {
                !matches!(
                    c.block_type,
                    BlockType::BulletList | BlockType::OrderedList | BlockType::TaskList
                )
            })
            .collect();
        for child in other {
            out.push('\n');
            render_block(child, indent + 2, out);
        }
    }
}

fn render_rich_text(items: &[RichText]) -> String {
    let mut out = String::new();
    for item in items {
        let mut text = escape_md(&item.text);
        let mut has_code = false;
        let mut href = None;
        for mark in &item.marks {
            match mark {
                RichTextMark::Bold => text = format!("**{text}**"),
                RichTextMark::Italic => text = format!("*{text}*"),
                RichTextMark::Strike => text = format!("~~{text}~~"),
                RichTextMark::Code => {
                    text = format!("`{}`", item.text);
                    has_code = true;
                }
                RichTextMark::Link { href: h } => href = Some(h.as_str()),
            }
        }
        if has_code {
            // code mark used raw text above
        }
        if let Some(h) = href {
            text = format!("[{text}]({h})");
        }
        out.push_str(&text);
    }
    out
}

fn escape_md(text: &str) -> String {
    text.replace('\\', "\\\\")
        .replace('*', "\\*")
        .replace('_', "\\_")
        .replace('`', "\\`")
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::render_markdown;
    use crate::docs::blocks::model::Block;

    #[test]
    fn a_list_items_paragraph_stays_on_the_marker_line() {
        let blocks: Vec<Block> = serde_json::from_value(json!([{
            "id": "00000000-0000-7000-8000-000000000001",
            "type": "task_list",
            "children": [
                {
                    "id": "00000000-0000-7000-8000-000000000002",
                    "type": "task_item",
                    "attrs": { "checked": true },
                    "children": [{
                        "id": "00000000-0000-7000-8000-000000000003",
                        "type": "paragraph",
                        "rich_text": [{ "text": "Update the roadmap" }]
                    }]
                },
                {
                    "id": "00000000-0000-7000-8000-000000000004",
                    "type": "task_item",
                    "children": [{
                        "id": "00000000-0000-7000-8000-000000000005",
                        "type": "paragraph",
                        "rich_text": [{ "text": "Review open bugs" }]
                    }]
                }
            ]
        }]))
        .unwrap();
        assert_eq!(
            render_markdown(&blocks),
            "- [x] Update the roadmap\n- [ ] Review open bugs\n"
        );
    }
}
