//! What a page's Markdown may refer to, checked on every save: its syntax and
//! links (`docs::markdown`), its files (only files of this page), and its tasks
//! (only tasks the editor can see, resolved in one query). A reference that
//! fails is `422` on `body`.

use sqlx::PgConnection;
use uuid::Uuid;

use crate::{
    docs::{
        markdown,
        repository::{self, links, page_links, user_links},
        values::MAX_TASK_LINKS,
    },
    error::{AppError, AppResult},
    workspaces::model::Viewer,
};

/// What a checked body contributes to the page.
pub struct CheckedBody {
    pub plain_text: String,
    pub task_ids: Vec<Uuid>,
    pub user_ids: Vec<Uuid>,
    pub page_ids: Vec<Uuid>,
}

pub async fn check_body(
    connection: &mut PgConnection,
    viewer: Viewer,
    workspace_id: Uuid,
    page_id: Uuid,
    body: &str,
) -> AppResult<CheckedBody> {
    let parsed = markdown::parse(body).map_err(|error| AppError::field("body", error.message()))?;

    let attached =
        repository::pages::attachments_among(&mut *connection, page_id, &parsed.attachments)
            .await?;
    if let Some(missing) = parsed.attachments.iter().find(|id| !attached.contains(id)) {
        return Err(AppError::field(
            "body",
            format!("file {missing} is not attached to this page"),
        ));
    }

    if parsed.tasks.len() > MAX_TASK_LINKS {
        return Err(AppError::field(
            "body",
            format!("a page can link at most {MAX_TASK_LINKS} tasks"),
        ));
    }
    let group_keys: Vec<String> = parsed
        .tasks
        .iter()
        .map(|key| key.group_key.clone())
        .collect();
    let numbers: Vec<i32> = parsed.tasks.iter().map(|key| key.number).collect();
    let visible = links::visible_tasks(
        &mut *connection,
        workspace_id,
        viewer.user_id,
        viewer.sees_all,
        &group_keys,
        &numbers,
    )
    .await?;
    let mut task_ids = Vec::with_capacity(parsed.tasks.len());
    for key in &parsed.tasks {
        let found = visible
            .iter()
            .find(|task| task.group_key == key.group_key && task.number == key.number);
        match found {
            Some(task) => task_ids.push(task.task_id),
            None => {
                return Err(AppError::field(
                    "body",
                    format!("{}-{} is not a task you can see", key.group_key, key.number),
                ));
            }
        }
    }

    if parsed.user_mentions.len() > MAX_TASK_LINKS {
        return Err(AppError::field("body", "too many user mentions"));
    }
    let visible_users =
        user_links::visible_users(&mut *connection, workspace_id, &parsed.user_mentions).await?;
    for id in &parsed.user_mentions {
        if !visible_users.contains(id) {
            return Err(AppError::field(
                "body",
                format!("user {id} is not visible in this workspace"),
            ));
        }
    }

    if parsed.page_links.len() > MAX_TASK_LINKS {
        return Err(AppError::field("body", "too many page links"));
    }
    let visible_pages = page_links::visible_pages(
        &mut *connection,
        workspace_id,
        viewer.user_id,
        viewer.sees_all,
        &parsed.page_links,
    )
    .await?;
    for id in &parsed.page_links {
        if !visible_pages.contains(id) {
            return Err(AppError::field(
                "body",
                format!("page {id} is not a page you can see"),
            ));
        }
    }

    Ok(CheckedBody {
        plain_text: parsed.plain_text,
        task_ids,
        user_ids: parsed.user_mentions,
        page_ids: parsed.page_links,
    })
}
