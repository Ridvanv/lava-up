use sqlx::PgExecutor;
use uuid::Uuid;

use super::model::{GitHubRefType, TaskGitHubLink};

#[allow(
    clippy::too_many_arguments,
    reason = "one argument per stored column or request part"
)]
pub async fn insert_link(
    executor: impl PgExecutor<'_>,
    id: Uuid,
    task_id: Uuid,
    workspace_id: Uuid,
    repo_owner: &str,
    repo_name: &str,
    ref_type: GitHubRefType,
    ref_name: &str,
    ref_url: Option<&str>,
    external_id: Option<&str>,
    created_by: Option<Uuid>,
) -> Result<TaskGitHubLink, sqlx::Error> {
    sqlx::query_file_as!(
        TaskGitHubLink,
        "queries/integrations/github/insert_link.sql",
        id,
        task_id,
        workspace_id,
        repo_owner,
        repo_name,
        ref_type.as_str(),
        ref_name,
        ref_url,
        external_id,
        created_by
    )
    .fetch_one(executor)
    .await
}

pub async fn list_for_task(
    executor: impl PgExecutor<'_>,
    task_id: Uuid,
) -> Result<Vec<TaskGitHubLink>, sqlx::Error> {
    sqlx::query_file_as!(
        TaskGitHubLink,
        "queries/integrations/github/list_for_task.sql",
        task_id
    )
    .fetch_all(executor)
    .await
}

pub async fn find(
    executor: impl PgExecutor<'_>,
    id: Uuid,
) -> Result<Option<TaskGitHubLink>, sqlx::Error> {
    sqlx::query_file_as!(TaskGitHubLink, "queries/integrations/github/find.sql", id)
        .fetch_optional(executor)
        .await
}

pub async fn delete(executor: impl PgExecutor<'_>, id: Uuid) -> Result<bool, sqlx::Error> {
    let res = sqlx::query_file!("queries/integrations/github/delete.sql", id)
        .execute(executor)
        .await?;
    Ok(res.rows_affected() > 0)
}

pub async fn insert_webhook_delivery(
    executor: impl PgExecutor<'_>,
    id: Uuid,
    delivery_id: &str,
    event: &str,
    signature_ok: bool,
    payload: &serde_json::Value,
) -> Result<bool, sqlx::Error> {
    let res = sqlx::query_file!(
        "queries/integrations/github/insert_webhook_delivery.sql",
        id,
        delivery_id,
        event,
        signature_ok,
        payload
    )
    .execute(executor)
    .await?;
    Ok(res.rows_affected() > 0)
}

pub async fn mark_webhook_processed(
    executor: impl PgExecutor<'_>,
    delivery_id: &str,
    error: Option<&str>,
) -> Result<(), sqlx::Error> {
    sqlx::query_file!(
        "queries/integrations/github/mark_webhook_processed.sql",
        delivery_id,
        error
    )
    .execute(executor)
    .await?;
    Ok(())
}
