use pulldown_cmark::{Event, Tag, TagEnd};

use super::super::model::{RichText, RichTextMark};

pub(super) fn parse_inline<'a, I>(events: &mut I, until: TagEnd) -> Vec<RichText>
where
    I: Iterator<Item = Event<'a>>,
{
    let mut out = Vec::new();
    let mut marks: Vec<RichTextMark> = Vec::new();
    for ev in events.by_ref() {
        match ev {
            Event::End(end) if end == until => break,
            Event::Start(Tag::Strong) => marks.push(RichTextMark::Bold),
            Event::End(TagEnd::Strong) => pop_mark(&mut marks, &RichTextMark::Bold),
            Event::Start(Tag::Emphasis) => marks.push(RichTextMark::Italic),
            Event::End(TagEnd::Emphasis) => pop_mark(&mut marks, &RichTextMark::Italic),
            Event::Start(Tag::Strikethrough) => marks.push(RichTextMark::Strike),
            Event::End(TagEnd::Strikethrough) => pop_mark(&mut marks, &RichTextMark::Strike),
            Event::Start(Tag::Link { dest_url, .. }) => marks.push(RichTextMark::Link {
                href: dest_url.to_string(),
            }),
            Event::End(TagEnd::Link) => pop_link(&mut marks),
            Event::Code(code) => out.push(RichText {
                text: code.into_string(),
                marks: with_mark(&marks, RichTextMark::Code),
            }),
            Event::Text(text) => out.push(RichText {
                text: text.into_string(),
                marks: marks.clone(),
            }),
            Event::SoftBreak | Event::HardBreak => out.push(RichText {
                text: "\n".into(),
                marks: marks.clone(),
            }),
            _ => {}
        }
    }
    coalesce_rich_text(out)
}

fn with_mark(marks: &[RichTextMark], mark: RichTextMark) -> Vec<RichTextMark> {
    let mut m = marks.to_vec();
    m.push(mark);
    m
}

fn pop_mark(marks: &mut Vec<RichTextMark>, mark: &RichTextMark) {
    if let Some(pos) = marks
        .iter()
        .rposition(|m| std::mem::discriminant(m) == std::mem::discriminant(mark))
    {
        marks.remove(pos);
    }
}

fn pop_link(marks: &mut Vec<RichTextMark>) {
    if let Some(pos) = marks
        .iter()
        .rposition(|m| matches!(m, RichTextMark::Link { .. }))
    {
        marks.remove(pos);
    }
}

fn coalesce_rich_text(mut items: Vec<RichText>) -> Vec<RichText> {
    let mut out: Vec<RichText> = Vec::new();
    for item in items.drain(..) {
        if item.text.is_empty() {
            continue;
        }
        if let Some(last) = out.last_mut()
            && last.marks == item.marks
        {
            last.text.push_str(&item.text);
            continue;
        }
        out.push(item);
    }
    out
}
