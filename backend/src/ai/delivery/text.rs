//! Cleaning up the writer's Markdown before it is saved.

/// Drops a code fence around the whole answer and a leading level-1 title.
pub(super) fn tidy(written: &str) -> String {
    let mut text = written.trim();
    if let Some(inner) = text
        .strip_prefix("```markdown")
        .or_else(|| text.strip_prefix("```md"))
        .or_else(|| text.strip_prefix("```"))
        && let Some(inner) = inner.trim_end().strip_suffix("```")
    {
        text = inner.trim();
    }
    if text.starts_with("# ") {
        text = text
            .split_once('\n')
            .map_or("", |(_, rest)| rest)
            .trim_start();
    }
    plain_task_links(text)
}

/// Writes task links as `[KEY](task:KEY)`: models bold the key and then link it, leaving stars that
/// cannot pair up (`[**WEB-1**](task:WEB-1)**, **[**WEB-4**](task:WEB-4)`). On a line with such a
/// link, stars inside and right around task links go; other lines are left as they are.
fn plain_task_links(markdown: &str) -> String {
    markdown
        .split('\n')
        .map(|line| {
            if line.contains("[*") || line.contains("[_") {
                plain_line(line)
            } else {
                line.to_owned()
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn plain_line(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut rest = line;
    while let Some(at) = rest.find("](task:") {
        let (before, after) = rest.split_at(at);
        let (Some(open), Some(close)) = (before.rfind('['), after.find(')')) else {
            break;
        };
        out.push_str(before[..open].trim_end_matches('*'));
        let key = before[open + 1..].trim_matches(|c| c == '*' || c == '_');
        out.push_str(&format!("[{key}]({})", &after[2..close]));
        rest = after[close + 1..].trim_start_matches('*');
    }
    out.push_str(rest);
    out
}

/// Makes refused Markdown acceptable: `<` no longer starts HTML, and links other than https,
/// mailto and task links keep only their text.
pub(super) fn sanitize(markdown: &str) -> String {
    let escaped = markdown.replace('<', "&lt;");
    let mut out = String::with_capacity(escaped.len());
    let mut rest = escaped.as_str();
    while let Some(start) = rest.find("](") {
        let (before, after) = rest.split_at(start);
        let Some(end) = after.find(')') else {
            break;
        };
        let target = &after[2..end];
        let allowed = ["https://", "http://", "mailto:", "task:"]
            .iter()
            .any(|scheme| target.starts_with(scheme));
        out.push_str(before);
        if allowed {
            out.push_str(&after[..=end]);
        } else {
            out.push(']');
        }
        rest = &after[end + 1..];
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tidy_drops_fences_and_title() {
        assert_eq!(tidy("```markdown\n# Title\n## A\ntext\n```"), "## A\ntext");
        assert_eq!(tidy("## A"), "## A");
    }

    #[test]
    fn task_links_lose_their_emphasis() {
        assert_eq!(
            tidy(
                "- [**WEB-1**](task:WEB-1) – *x*\n- [**WEB-1**](task:WEB-1)**, **[**WEB-4**](task:WEB-4)**, **[**WEB-35**](task:WEB-35) open\n**[WEB-6](task:WEB-6) done**"
            ),
            "- [WEB-1](task:WEB-1) – *x*\n- [WEB-1](task:WEB-1), [WEB-4](task:WEB-4), [WEB-35](task:WEB-35) open\n**[WEB-6](task:WEB-6) done**"
        );
    }

    #[test]
    fn sanitize_keeps_allowed_links_only() {
        assert_eq!(
            sanitize("[WEB-1](task:WEB-1) [x](/relative) [y](https://a.b) <b>"),
            "[WEB-1](task:WEB-1) [x] [y](https://a.b) &lt;b>"
        );
    }
}
