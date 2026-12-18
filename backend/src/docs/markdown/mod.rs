//! Markdown for doc pages: GitHub-flavoured (headings, lists, task lists,
//! tables, emphasis, links, images), parsed by `pulldown-cmark`. Nothing is
//! rendered here: the source is stored as written, and clients render it.
//!
//! Parsing checks the source and collects what the rest of the backend needs:
//! - raw HTML is refused, so a page never holds HTML a client could run;
//! - links and images may use `http`, `https`, `mailto`, `attachment:<id>`
//!   (a file of the same page) and `task:<KEY>` (a task, e.g. `task:WEB-142`);
//!   any other scheme, and relative URLs, are refused;
//! - the text without markup, for search.

mod reference;

pub use reference::TaskKey;

use pulldown_cmark::{Event, Options, Parser, Tag, TagEnd};
use uuid::Uuid;

/// What a page's source contains, as the backend needs it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Parsed {
    /// The text without markup, words separated by single spaces.
    pub plain_text: String,
    /// Files of the page the source links to.
    pub attachments: Vec<Uuid>,
    /// Tasks the source links to.
    pub tasks: Vec<TaskKey>,
    /// Users mentioned by `user:<id>` links.
    pub user_mentions: Vec<Uuid>,
    /// Pages linked by `page:<id>` links.
    pub page_links: Vec<Uuid>,
}

/// A reason the source is refused. Clients show the message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MarkdownError {
    RawHtml,
    LinkScheme(String),
    BadReference(String),
}

impl MarkdownError {
    pub fn message(&self) -> String {
        match self {
            Self::RawHtml => "raw HTML is not allowed; use Markdown instead".into(),
            Self::LinkScheme(scheme) if scheme.is_empty() => {
                "links must start with http:, https:, mailto:, attachment:, task:, user: or page:"
                    .into()
            }
            Self::LinkScheme(scheme) => format!(
                "the link scheme {scheme}: is not allowed; use http:, https:, mailto:, attachment:, task:, user: or page:"
            ),
            Self::BadReference(link) => format!("{link} is not a valid file or task reference"),
        }
    }
}

const OPTIONS: Options = Options::ENABLE_TABLES
    .union(Options::ENABLE_STRIKETHROUGH)
    .union(Options::ENABLE_TASKLISTS);

/// Checks Markdown `source` and collects its references and plain text.
pub fn parse(source: &str) -> Result<Parsed, MarkdownError> {
    let mut parsed = Parsed::default();
    for event in Parser::new_ext(source, OPTIONS) {
        match event {
            Event::Html(_) | Event::InlineHtml(_) => return Err(MarkdownError::RawHtml),
            Event::Start(Tag::Link { dest_url, .. } | Tag::Image { dest_url, .. }) => {
                reference::check_link(&dest_url, &mut parsed)?;
            }
            Event::Text(text) | Event::Code(text) => {
                parsed.plain_text.push_str(&text);
                parsed.plain_text.push(' ');
            }
            Event::SoftBreak | Event::HardBreak => parsed.plain_text.push(' '),
            Event::End(
                TagEnd::Paragraph | TagEnd::Heading(_) | TagEnd::Item | TagEnd::TableCell,
            ) => {
                parsed.plain_text.push(' ');
            }
            _ => {}
        }
    }
    parsed.plain_text = parsed
        .plain_text
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    parsed.attachments.sort();
    parsed.attachments.dedup();
    parsed
        .tasks
        .sort_by(|a, b| (&a.group_key, a.number).cmp(&(&b.group_key, b.number)));
    parsed.tasks.dedup();
    parsed.user_mentions.sort();
    parsed.user_mentions.dedup();
    parsed.page_links.sort();
    parsed.page_links.dedup();
    Ok(parsed)
}

#[cfg(test)]
mod tests;
