//! Completed-sprint history for a sprint overview.

use sqlx::{PgExecutor, types::Json};
use uuid::Uuid;

use crate::{reporting::model::SprintHistory, sprints::model::SprintCompletion};

/// The SQL row keeps the recorded completion as JSON, as it is stored.
struct HistoryRow {
    id: Uuid,
    name: String,
    end_date: time::Date,
    completed_at: time::OffsetDateTime,
    completion: Json<SprintCompletion>,
}

/// The 20 most recent completions of a group's sprints, newest first.
pub async fn of_group(
    executor: impl PgExecutor<'_>,
    group_id: Uuid,
) -> Result<Vec<SprintHistory>, sqlx::Error> {
    let rows = sqlx::query_file_as!(
        HistoryRow,
        "queries/reporting/history/of_group.sql",
        group_id,
    )
    .fetch_all(executor)
    .await?;
    Ok(rows
        .into_iter()
        .map(|row| SprintHistory {
            id: row.id,
            name: row.name,
            end_date: row.end_date,
            completed_at: row.completed_at,
            completion: row.completion.0,
        })
        .collect())
}
