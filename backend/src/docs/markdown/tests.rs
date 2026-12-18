//! Markdown checks: what is refused, and what is collected.

use uuid::Uuid;

use super::{MarkdownError, TaskKey, parse};

#[test]
fn plain_text_drops_the_markup() {
    let parsed = parse("# Release\n\n- **Ship** the `login` fix\n- [ ] ~~old~~ check\n\n| a | b |\n|---|---|\n| 1 | 2 |\n")
        .unwrap();
    // Struck-through text is still text, so search finds it.
    assert_eq!(
        parsed.plain_text,
        "Release Ship the login fix old check a b 1 2"
    );
}

#[test]
fn raw_html_is_refused_in_any_form() {
    assert_eq!(
        parse("<script>alert(1)</script>"),
        Err(MarkdownError::RawHtml)
    );
    assert_eq!(
        parse("Text with <b>bold</b> HTML"),
        Err(MarkdownError::RawHtml)
    );
}

#[test]
fn only_known_link_schemes_are_allowed() {
    assert!(parse("[ok](https://example.com) and [mail](mailto:a@example.com)").is_ok());
    assert_eq!(
        parse("[bad](javascript:alert(1))"),
        Err(MarkdownError::LinkScheme("javascript".into()))
    );
    assert_eq!(
        parse("[relative](/api/v1/tasks)"),
        Err(MarkdownError::LinkScheme(String::new()))
    );
}

#[test]
fn file_and_task_references_are_collected() {
    let file = Uuid::now_v7();
    let source =
        format!("![diagram](attachment:{file}) see [WEB-142](task:WEB-142) and [b](task:web-7)");
    let parsed = parse(&source).unwrap();
    assert_eq!(parsed.attachments, vec![file]);
    // Sorted by group key, then number.
    assert_eq!(
        parsed.tasks,
        vec![
            TaskKey {
                group_key: "WEB".into(),
                number: 7
            },
            TaskKey {
                group_key: "WEB".into(),
                number: 142
            },
        ]
    );
    assert_eq!(
        parse("[x](attachment:not-an-id)"),
        Err(MarkdownError::BadReference("attachment:not-an-id".into()))
    );
    assert_eq!(
        parse("[x](task:WEB)"),
        Err(MarkdownError::BadReference("task:WEB".into()))
    );
}

#[test]
fn code_blocks_count_as_text() {
    let parsed = parse("```\nlet x = 1;\n```\n").unwrap();
    assert_eq!(parsed.plain_text, "let x = 1;");
}
