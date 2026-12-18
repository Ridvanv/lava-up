//! The health endpoint, `GET /`: database and Redis status plus database uptime.
//!
//! `200` when the database is reachable, `503` when it is not, always with the
//! same JSON shape so monitoring can read it either way. Redis is reported but
//! never fails the check: the app keeps working without it (no cache, local
//! rate limits).

use axum::{Json, extract::State, http::StatusCode};
use serde::Serialize;
use sqlx::PgPool;

use crate::infra::cache::Cache;

#[derive(Serialize)]
pub struct Health {
    /// `ok` or `unavailable` (follows the database).
    status: &'static str,
    database: &'static str,
    redis: &'static str,
    /// Seconds since the Postgres server started; `null` while it is unreachable.
    database_uptime_seconds: Option<i64>,
}

pub async fn check(
    State(db): State<PgPool>,
    State(cache): State<Cache>,
) -> (StatusCode, Json<Health>) {
    let uptime = sqlx::query_file_scalar!("queries/http/health/check.sql")
        .fetch_one(&db)
        .await
        .map_err(|error| tracing::warn!(error = %error, "health check: database unreachable"))
        .ok();
    let redis = if cache.is_available().await {
        "ok"
    } else {
        "unavailable"
    };

    let (status_code, status, database) = match uptime {
        Some(_) => (StatusCode::OK, "ok", "ok"),
        None => (
            StatusCode::SERVICE_UNAVAILABLE,
            "unavailable",
            "unavailable",
        ),
    };
    let health = Health {
        status,
        database,
        redis,
        database_uptime_seconds: uptime,
    };
    (status_code, Json(health))
}
