//! SQL for the teams on a group. No business rules here.

use sqlx::PgExecutor;
use uuid::Uuid;

/// Ids of the teams on the group, by team name.
pub async fn ids(executor: impl PgExecutor<'_>, group_id: Uuid) -> Result<Vec<Uuid>, sqlx::Error> {
    sqlx::query_file_scalar!("queries/groups/teams/ids.sql", group_id)
        .fetch_all(executor)
        .await
}

/// Puts the team on the group (its people join through a trigger). `false` if it already was.
pub async fn link(
    executor: impl PgExecutor<'_>,
    group_id: Uuid,
    workspace_id: Uuid,
    team_id: Uuid,
    added_by: Option<Uuid>,
) -> Result<bool, sqlx::Error> {
    let result = sqlx::query_file!(
        "queries/groups/teams/link.sql",
        group_id,
        workspace_id,
        team_id,
        added_by
    )
    .execute(executor)
    .await?;
    Ok(result.rows_affected() == 1)
}

/// Takes the team off the group (people only in through it leave). `false` if it was not on it.
pub async fn unlink(
    executor: impl PgExecutor<'_>,
    group_id: Uuid,
    team_id: Uuid,
) -> Result<bool, sqlx::Error> {
    let result = sqlx::query_file!("queries/groups/teams/unlink.sql", group_id, team_id)
        .execute(executor)
        .await?;
    Ok(result.rows_affected() == 1)
}
