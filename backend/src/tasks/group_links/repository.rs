use sqlx::PgExecutor;
use uuid::Uuid;

use super::model::TaskGroupLink;

pub async fn list_for_task(
    ex: impl PgExecutor<'_>,
    task_id: Uuid,
) -> Result<Vec<TaskGroupLink>, sqlx::Error> {
    sqlx::query_file_as!(
        TaskGroupLink,
        "queries/tasks/group_links/list_for_task.sql",
        task_id
    )
    .fetch_all(ex)
    .await
}

pub async fn list_group_ids_for_task(
    ex: impl PgExecutor<'_>,
    task_id: Uuid,
) -> Result<Vec<Uuid>, sqlx::Error> {
    sqlx::query_file_scalar!(
        "queries/tasks/group_links/list_group_ids_for_task.sql",
        task_id
    )
    .fetch_all(ex)
    .await
}

pub async fn list_group_ids_for_tasks(
    ex: impl PgExecutor<'_>,
    task_ids: &[Uuid],
) -> Result<Vec<(Uuid, Uuid)>, sqlx::Error> {
    let rows = sqlx::query_file!(
        "queries/tasks/group_links/list_group_ids_for_tasks.sql",
        task_ids
    )
    .fetch_all(ex)
    .await?;
    Ok(rows.into_iter().map(|r| (r.task_id, r.group_id)).collect())
}

pub async fn insert(
    ex: impl PgExecutor<'_>,
    task_id: Uuid,
    group_id: Uuid,
    created_by: Option<Uuid>,
) -> Result<bool, sqlx::Error> {
    let rows = sqlx::query_file!(
        "queries/tasks/group_links/insert.sql",
        task_id,
        group_id,
        created_by
    )
    .execute(ex)
    .await?
    .rows_affected();
    Ok(rows > 0)
}

pub async fn delete(
    ex: impl PgExecutor<'_>,
    task_id: Uuid,
    group_id: Uuid,
) -> Result<bool, sqlx::Error> {
    let rows = sqlx::query_file!("queries/tasks/group_links/delete.sql", task_id, group_id)
        .execute(ex)
        .await?
        .rows_affected();
    Ok(rows > 0)
}
