//! Rule lookups and checkpoints used only by the worker.

use sqlx::{PgExecutor, types::Json};
use uuid::Uuid;

use crate::automations::{
    config::{Action, Condition, Trigger},
    model::Automation,
};

/// All enabled rules of a group.
pub async fn enabled_of_group(
    executor: impl PgExecutor<'_>,
    group_id: Uuid,
) -> Result<Vec<Automation>, sqlx::Error> {
    sqlx::query_file_as!(
        Automation,
        "queries/automations/worker/enabled_of_group.sql",
        group_id,
    )
    .fetch_all(executor)
    .await
}

/// All enabled rules of a workspace, including archived groups. The engine
/// rechecks the group before it runs any action.
pub async fn enabled_of_workspace(
    executor: impl PgExecutor<'_>,
    workspace_id: Uuid,
) -> Result<Vec<Automation>, sqlx::Error> {
    sqlx::query_file_as!(
        Automation,
        "queries/automations/worker/enabled_of_workspace.sql",
        workspace_id,
    )
    .fetch_all(executor)
    .await
}

/// Advances the checkpoint only when the activity is newer than the stored one.
pub async fn advance_checkpoint(
    executor: impl PgExecutor<'_>,
    id: Uuid,
    checkpoint: Uuid,
) -> Result<(), sqlx::Error> {
    sqlx::query_file!(
        "queries/automations/worker/advance_checkpoint.sql",
        id,
        checkpoint,
    )
    .execute(executor)
    .await?;
    Ok(())
}
