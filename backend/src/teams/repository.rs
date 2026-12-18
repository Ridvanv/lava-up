//! SQL for teams. No business rules here.

use sqlx::PgExecutor;
use time::OffsetDateTime;
use uuid::Uuid;

use crate::users::model::UserStatus;

/// One team name per company, ignoring case.
pub const NAME_UNIQUE_INDEX: &str = "teams_name_key";

pub struct TeamRow {
    pub id: Uuid,
    pub name: String,
    pub color: String,
    pub description: Option<String>,
    pub created_at: OffsetDateTime,
    pub list_count: i64,
}

pub struct TeamMemberRow {
    pub team_id: Uuid,
    pub user_id: Uuid,
    pub email: String,
    pub display_name: String,
    pub status: UserStatus,
}

/// Every team (or only `ids`), by name.
pub async fn list(
    executor: impl PgExecutor<'_>,
    ids: Option<&[Uuid]>,
) -> Result<Vec<TeamRow>, sqlx::Error> {
    sqlx::query_file_as!(TeamRow, "queries/teams/list.sql", ids)
        .fetch_all(executor)
        .await
}

/// The people of the teams, by name.
pub async fn members(
    executor: impl PgExecutor<'_>,
    team_ids: &[Uuid],
) -> Result<Vec<TeamMemberRow>, sqlx::Error> {
    sqlx::query_file_as!(TeamMemberRow, "queries/teams/members.sql", team_ids)
        .fetch_all(executor)
        .await
}

pub async fn exists(executor: impl PgExecutor<'_>, id: Uuid) -> Result<bool, sqlx::Error> {
    sqlx::query_file_scalar!("queries/teams/exists.sql", id)
        .fetch_one(executor)
        .await
}

pub async fn insert(
    executor: impl PgExecutor<'_>,
    name: &str,
    color: &str,
    description: Option<&str>,
    created_by: Uuid,
) -> Result<Uuid, sqlx::Error> {
    sqlx::query_file_scalar!(
        "queries/teams/insert.sql",
        name,
        color,
        description,
        created_by
    )
    .fetch_one(executor)
    .await
}

/// Returns `false` if there is no such team.
pub async fn update(
    executor: impl PgExecutor<'_>,
    id: Uuid,
    name: Option<&str>,
    color: Option<&str>,
    description: Option<Option<&str>>,
) -> Result<bool, sqlx::Error> {
    let result = sqlx::query_file!(
        "queries/teams/update.sql",
        id,
        name,
        color,
        description.is_some(),
        description.flatten(),
    )
    .execute(executor)
    .await?;
    Ok(result.rows_affected() == 1)
}

pub async fn unlink_all(executor: impl PgExecutor<'_>, id: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query_file!("queries/teams/unlink_all.sql", id)
        .execute(executor)
        .await?;
    Ok(())
}

/// Returns `false` if there is no such team.
pub async fn delete(executor: impl PgExecutor<'_>, id: Uuid) -> Result<bool, sqlx::Error> {
    let result = sqlx::query_file!("queries/teams/delete.sql", id)
        .execute(executor)
        .await?;
    Ok(result.rows_affected() == 1)
}

pub async fn add_member(
    executor: impl PgExecutor<'_>,
    team_id: Uuid,
    user_id: Uuid,
    added_by: Uuid,
) -> Result<(), sqlx::Error> {
    sqlx::query_file!("queries/teams/add_member.sql", team_id, user_id, added_by)
        .execute(executor)
        .await?;
    Ok(())
}

/// Returns `false` if they were not in the team.
pub async fn remove_member(
    executor: impl PgExecutor<'_>,
    team_id: Uuid,
    user_id: Uuid,
) -> Result<bool, sqlx::Error> {
    let result = sqlx::query_file!("queries/teams/remove_member.sql", team_id, user_id)
        .execute(executor)
        .await?;
    Ok(result.rows_affected() == 1)
}
