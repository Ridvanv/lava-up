//! Database pool, migrations and small SQL helpers.

use std::time::Duration;

use sqlx::{
    PgPool,
    migrate::Migrator,
    postgres::{PgPoolOptions, types::PgInterval},
};

use crate::config::Config;

/// Migrations embedded into the binary at compile time from `./migrations`.
pub static MIGRATOR: Migrator = sqlx::migrate!("./migrations");

pub async fn connect(config: &Config) -> Result<PgPool, sqlx::Error> {
    PgPoolOptions::new()
        .max_connections(config.database_max_connections)
        .acquire_timeout(Duration::from_secs(5))
        .connect(&config.database_url)
        .await
}

/// Converts a duration into a Postgres `interval` so time math happens in the database
/// (`now() + $1`), using one clock for every comparison.
pub fn interval(duration: Duration) -> PgInterval {
    PgInterval {
        months: 0,
        days: 0,
        microseconds: i64::try_from(duration.as_micros()).unwrap_or(i64::MAX),
    }
}

/// True when `error` is a unique violation of the named constraint or index.
pub fn is_unique_violation(error: &sqlx::Error, constraint: &str) -> bool {
    matches!(error, sqlx::Error::Database(database_error)
        if database_error.is_unique_violation() && database_error.constraint() == Some(constraint))
}

/// True when `error` is a foreign-key violation of the named constraint.
pub fn is_foreign_key_violation(error: &sqlx::Error, constraint: &str) -> bool {
    matches!(error, sqlx::Error::Database(database_error)
        if database_error.is_foreign_key_violation()
            && database_error.constraint() == Some(constraint))
}

/// True when `error` is the violation of an `ON DELETE RESTRICT` foreign key
/// (SQLSTATE 23001, which Postgres reports instead of the usual foreign-key
/// violation) with the given name.
pub fn is_restrict_violation(error: &sqlx::Error, constraint: &str) -> bool {
    const RESTRICT_VIOLATION: &str = "23001";
    matches!(error, sqlx::Error::Database(database_error)
        if database_error.code().as_deref() == Some(RESTRICT_VIOLATION)
            && database_error.constraint() == Some(constraint))
}
