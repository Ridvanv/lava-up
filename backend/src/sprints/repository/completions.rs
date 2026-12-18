//! Recording what a sprint achieved when it is completed.

use sqlx::PgExecutor;
use uuid::Uuid;

/// Records the sprint's results over its non-archived tasks: all of them,
/// the completed and cancelled ones that stay, and the work about to leave
/// (`moving_task_ids` with their whole subtrees, finished subtasks
/// included, since subtasks follow their parent). The three groups never
/// overlap. Call before moving that work.
pub async fn record_completion(
    executor: impl PgExecutor<'_>,
    sprint_id: Uuid,
    moving_task_ids: &[Uuid],
    moved_to_sprint_id: Option<Uuid>,
    completed_by: Uuid,
) -> Result<(), sqlx::Error> {
    sqlx::query_file!(
        "queries/sprints/completions/record_completion.sql",
        sprint_id,
        moving_task_ids,
        moved_to_sprint_id,
        completed_by,
    )
    .execute(executor)
    .await?;
    Ok(())
}
