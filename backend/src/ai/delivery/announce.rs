//! The message in the space's channel that points to a new document.

use uuid::Uuid;

use super::write::Job;
use crate::chat::{
    ChatService,
    model::{Mention, MentionKind},
};

/// Posts "New delivery document …" in the space's channel. Failing to post never fails the
/// document; it is logged instead.
pub(super) async fn announce(chat: &ChatService, job: &Job, doc_id: Uuid) -> bool {
    let (space_id, group, sprints) = (job.space_id, &job.group, &job.sprints);
    let (name, task_count) = (job.name.as_str(), job.task_count);
    let (requester, requester_id) = (job.requester.name.as_str(), job.requester.viewer.user_id);
    let mut mentions = vec![
        Mention {
            kind: MentionKind::Doc,
            reference: doc_id.to_string(),
            label: name.to_owned(),
            workspace_id: Some(space_id),
        },
        Mention {
            kind: MentionKind::List,
            reference: group.id.to_string(),
            label: group.name.clone(),
            workspace_id: Some(space_id),
        },
    ];
    let sprint_tokens: Vec<String> = sprints
        .iter()
        .map(|sprint| {
            mentions.push(Mention {
                kind: MentionKind::Sprint,
                reference: sprint.id.to_string(),
                label: sprint.name.clone(),
                workspace_id: Some(space_id),
            });
            format!("@{}", sprint.name)
        })
        .collect();
    mentions.push(Mention {
        kind: MentionKind::User,
        reference: requester_id.to_string(),
        label: requester.to_owned(),
        workspace_id: None,
    });
    let scope = if sprint_tokens.is_empty() {
        "the backlog".to_owned()
    } else {
        sprint_tokens.join(", ")
    };
    let tasks = if task_count == 1 { "task" } else { "tasks" };
    let body = format!(
        "📄 New delivery document for @{list} ({scope}): @{name}\nIt covers {task_count} {tasks} \
in acceptance or done, written by AI from their work notes for @{requester}. Review it before \
sharing it with the client.",
        list = group.name,
    );
    match chat.post_system(space_id, &body, mentions).await {
        Ok(posted) => posted.is_some(),
        Err(error) => {
            tracing::warn!(%error, %doc_id, "could not announce the delivery document");
            false
        }
    }
}
