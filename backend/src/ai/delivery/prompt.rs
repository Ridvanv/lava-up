//! What the writer gets: the instructions, the work as JSON, and the document's name.

use serde_json::json;

use super::{SprintRow, TaskRow};
use crate::{
    ai::dto::{CreateDeliveryDocumentRequest, DocumentLanguage},
    groups,
};

/// "Sprint 4 + Sprint 5", "Backlog" or "Sprint 4 + backlog".
pub(super) fn scope_label(sprints: &[SprintRow], backlog: bool) -> String {
    let mut parts: Vec<String> = sprints.iter().map(|sprint| sprint.name.clone()).collect();
    if backlog {
        parts.push(if parts.is_empty() {
            "Backlog".into()
        } else {
            "backlog".into()
        });
    }
    parts.join(" + ")
}

pub(super) fn document_name(
    title: Option<&str>,
    list: &str,
    scope: &str,
    language: DocumentLanguage,
) -> String {
    let name = match title.map(str::trim).filter(|title| !title.is_empty()) {
        Some(title) => title.to_owned(),
        None => {
            let prefix = match language {
                DocumentLanguage::Nl => "Opleverdocument",
                DocumentLanguage::En => "Delivery document",
            };
            format!("{prefix} {list} – {scope}")
        }
    };
    name.chars().take(100).collect::<String>().trim().to_owned()
}

pub(super) fn system_prompt(language: DocumentLanguage) -> String {
    let (language, headings) = match language {
        DocumentLanguage::Nl => (
            "Dutch",
            [
                "Samenvatting",
                "Scope",
                "Opgeleverd",
                "Testen en acceptatie",
                "Open punten",
                "Bijlage: takenoverzicht",
            ],
        ),
        DocumentLanguage::En => (
            "English",
            [
                "Summary",
                "Scope",
                "Delivered",
                "How to accept",
                "Open points",
                "Appendix: task overview",
            ],
        ),
    };
    format!(
        "You write an \"opleverdocument\": the delivery document a software team hands to its \
client or product owner when work goes to acceptance. You get the project, the sprints and the \
tasks that are in acceptance or done. Each task has its work notes: what the person who did the \
work wrote when moving it to a status such as Acceptance. Tasks also carry assignees, story points \
and logged time.

Write in {language}, for readers who are not developers: clear, concrete and short.

Format: GitHub-flavoured Markdown only. No raw HTML. Do not start with a title (the page has one) \
and do not wrap the document in a code block. The first time you mention a task, link it as \
[KEY](task:KEY) with its key, for example [WEB-12](task:WEB-12), with no bold or italics in or \
around the link. Use no other links, except https \
links that appear in the work notes.

Use these sections, as level-2 headings, in this order:
## {0}
Two to four sentences: what was delivered and what it means for the user.
## {1}
The sprints or backlog covered, their dates and goals, the number of tasks and the total logged time.
## {2}
Group related tasks under level-3 headings by theme (infer themes from titles and notes). For \
each task, say what changed from the user's point of view, based on its work notes. Mention the \
status when a task is not done yet.
## {3}
Per theme, concrete steps a reviewer follows to check the work, as a checklist (- [ ] ...).
## {4}
Tasks still in acceptance, tasks without work notes, risks, known limitations and follow-ups. \
When a task has no work notes, say so; never fill the gap with guesses.
## {5}
A table with the columns Key, Title, Status, Assignees and Logged time.

Be factual: use only the information you are given. Never invent features, numbers or test \
results.",
        headings[0], headings[1], headings[2], headings[3], headings[4], headings[5],
    )
}

pub(super) fn prompt_input(
    space: &str,
    group: &groups::model::Group,
    sprints: &[SprintRow],
    tasks: &[TaskRow],
    request: &CreateDeliveryDocumentRequest,
) -> String {
    let total_minutes: i64 = tasks.iter().map(|task| task.logged_minutes).sum();
    let data = json!({
        "space": space,
        "list": group.name,
        "task_key_prefix": group.key,
        "includes_backlog": request.include_backlog,
        "sprints": sprints.iter().map(|sprint| json!({
            "name": sprint.name,
            "goal": sprint.goal,
            "start": sprint.start_date.to_string(),
            "end": sprint.end_date.to_string(),
            "status": sprint.status,
        })).collect::<Vec<_>>(),
        "total_logged_time": duration(total_minutes),
        "tasks": tasks.iter().map(|task| json!({
            "key": task.key,
            "title": task.title,
            "description": task.description,
            "subtask": task.is_subtask,
            "status": task.status_name,
            "status_category": task.status_category,
            "story_points": task.story_points,
            "sprint": task.sprint_name,
            "assignees": task.assignees,
            "logged_time": duration(task.logged_minutes),
            "work_notes": task.work_notes,
        })).collect::<Vec<_>>(),
    });
    let mut input = format!(
        "Write the document for this work. The data is JSON:\n\n{}",
        serde_json::to_string_pretty(&data).unwrap_or_default()
    );
    if let Some(extra) = request
        .instructions
        .as_deref()
        .map(str::trim)
        .filter(|extra| !extra.is_empty())
    {
        input.push_str("\n\nExtra instructions from the person who asked for it:\n");
        input.push_str(extra);
    }
    input
}

/// "3h 20m", "45m" or "0m".
pub(super) fn duration(minutes: i64) -> String {
    match (minutes / 60, minutes % 60) {
        (0, rest) => format!("{rest}m"),
        (hours, 0) => format!("{hours}h"),
        (hours, rest) => format!("{hours}h {rest}m"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn durations_read_naturally() {
        assert_eq!(duration(0), "0m");
        assert_eq!(duration(60), "1h");
        assert_eq!(duration(200), "3h 20m");
    }
}
