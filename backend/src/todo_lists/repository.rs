use super::model::{TodoItem, TodoList};
use sqlx::PgExecutor;
use uuid::Uuid;

pub async fn insert_list(
    ex: impl PgExecutor<'_>,
    id: Uuid,
    workspace_id: Uuid,
    name: &str,
    description: Option<&str>,
    created_by: Option<Uuid>,
) -> Result<TodoList, sqlx::Error> {
    sqlx::query_file_as!(
        TodoList,
        "queries/todo_lists/insert_list.sql",
        id,
        workspace_id,
        name,
        description,
        created_by
    )
    .fetch_one(ex)
    .await
}
pub async fn find_list(ex: impl PgExecutor<'_>, id: Uuid) -> Result<Option<TodoList>, sqlx::Error> {
    sqlx::query_file_as!(TodoList, "queries/todo_lists/find_list.sql", id)
        .fetch_optional(ex)
        .await
}
pub async fn list_lists(
    ex: impl PgExecutor<'_>,
    workspace_id: Uuid,
    archived: bool,
) -> Result<Vec<TodoList>, sqlx::Error> {
    sqlx::query_file_as!(
        TodoList,
        "queries/todo_lists/list_lists.sql",
        workspace_id,
        archived
    )
    .fetch_all(ex)
    .await
}
pub async fn update_list(
    ex: impl PgExecutor<'_>,
    id: Uuid,
    name: &str,
    description: Option<&str>,
) -> Result<TodoList, sqlx::Error> {
    sqlx::query_file_as!(
        TodoList,
        "queries/todo_lists/update_list.sql",
        id,
        name,
        description
    )
    .fetch_one(ex)
    .await
}
pub async fn set_archived(
    ex: impl PgExecutor<'_>,
    id: Uuid,
    archived: bool,
) -> Result<TodoList, sqlx::Error> {
    sqlx::query_file_as!(
        TodoList,
        "queries/todo_lists/set_archived.sql",
        id,
        archived
    )
    .fetch_one(ex)
    .await
}
pub async fn count_lists(ex: impl PgExecutor<'_>, workspace_id: Uuid) -> Result<i64, sqlx::Error> {
    sqlx::query_file_scalar!("queries/todo_lists/count_lists.sql", workspace_id)
        .fetch_one(ex)
        .await
}
pub async fn list_items(
    ex: impl PgExecutor<'_>,
    todo_list_id: Uuid,
) -> Result<Vec<TodoItem>, sqlx::Error> {
    sqlx::query_file_as!(TodoItem, "queries/todo_lists/list_items.sql", todo_list_id)
        .fetch_all(ex)
        .await
}
pub async fn find_item(ex: impl PgExecutor<'_>, id: Uuid) -> Result<Option<TodoItem>, sqlx::Error> {
    sqlx::query_file_as!(TodoItem, "queries/todo_lists/find_item.sql", id)
        .fetch_optional(ex)
        .await
}
pub async fn next_position(
    ex: impl PgExecutor<'_>,
    todo_list_id: Uuid,
) -> Result<i32, sqlx::Error> {
    Ok(
        sqlx::query_file_scalar!("queries/todo_lists/next_position.sql", todo_list_id)
            .fetch_one(ex)
            .await? as i32,
    )
}
pub async fn count_items(ex: impl PgExecutor<'_>, todo_list_id: Uuid) -> Result<i64, sqlx::Error> {
    sqlx::query_file_scalar!("queries/todo_lists/count_items.sql", todo_list_id)
        .fetch_one(ex)
        .await
}
pub async fn insert_item(
    ex: impl PgExecutor<'_>,
    id: Uuid,
    todo_list_id: Uuid,
    workspace_id: Uuid,
    text: &str,
    position: i32,
    created_by: Option<Uuid>,
) -> Result<TodoItem, sqlx::Error> {
    sqlx::query_file_as!(
        TodoItem,
        "queries/todo_lists/insert_item.sql",
        id,
        todo_list_id,
        workspace_id,
        text,
        position,
        created_by
    )
    .fetch_one(ex)
    .await
}
pub async fn update_item(
    ex: impl PgExecutor<'_>,
    id: Uuid,
    text: &str,
    done: bool,
    position: i32,
) -> Result<TodoItem, sqlx::Error> {
    sqlx::query_file_as!(
        TodoItem,
        "queries/todo_lists/update_item.sql",
        id,
        text,
        done,
        position
    )
    .fetch_one(ex)
    .await
}
pub async fn delete_item(ex: impl PgExecutor<'_>, id: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query_file!("queries/todo_lists/delete_item.sql", id)
        .execute(ex)
        .await?;
    Ok(())
}
