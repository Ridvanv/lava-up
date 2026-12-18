use sqlx::PgExecutor;
use uuid::Uuid;

use super::{PushDevice, PushPlatform, PushPreference};

pub async fn list_devices(
    db: impl PgExecutor<'_>,
    user_id: Uuid,
) -> Result<Vec<PushDevice>, sqlx::Error> {
    sqlx::query_file_as!(PushDevice, "queries/push/list_devices.sql", user_id)
        .fetch_all(db)
        .await
}

pub async fn upsert_device(
    db: impl PgExecutor<'_>,
    user_id: Uuid,
    platform: PushPlatform,
    token: &str,
    app_id: Option<&str>,
    device_name: Option<&str>,
) -> Result<PushDevice, sqlx::Error> {
    sqlx::query_file_as!(
        PushDevice,
        "queries/push/upsert_device.sql",
        user_id,
        platform as PushPlatform,
        token,
        app_id,
        device_name,
    )
    .fetch_one(db)
    .await
}

pub async fn unregister_device(
    db: impl PgExecutor<'_>,
    user_id: Uuid,
    id: Uuid,
) -> Result<bool, sqlx::Error> {
    let row = sqlx::query_file_scalar!("queries/push/unregister_device.sql", user_id, id)
        .fetch_optional(db)
        .await?;
    Ok(row.is_some())
}

pub async fn get_preference(
    db: impl PgExecutor<'_>,
    user_id: Uuid,
) -> Result<PushPreference, sqlx::Error> {
    let row = sqlx::query_file_as!(PushPreference, "queries/push/get_preference.sql", user_id)
        .fetch_one(db)
        .await?;
    Ok(row)
}

pub async fn set_preference(
    db: impl PgExecutor<'_>,
    user_id: Uuid,
    push_enabled: bool,
) -> Result<PushPreference, sqlx::Error> {
    sqlx::query_file_as!(
        PushPreference,
        "queries/push/set_preference.sql",
        user_id,
        push_enabled,
    )
    .fetch_one(db)
    .await
}

pub async fn active_devices_for_push(
    db: impl PgExecutor<'_>,
    user_id: Uuid,
) -> Result<Vec<PushDevice>, sqlx::Error> {
    sqlx::query_file_as!(
        PushDevice,
        "queries/push/active_devices_for_push.sql",
        user_id
    )
    .fetch_all(db)
    .await
}

pub async fn invalidate_device(db: impl PgExecutor<'_>, id: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query_file!("queries/push/invalidate_device.sql", id)
        .execute(db)
        .await?;
    Ok(())
}

pub async fn touch_device(db: impl PgExecutor<'_>, id: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query_file!("queries/push/touch_device.sql", id)
        .execute(db)
        .await?;
    Ok(())
}

pub async fn invalidate_all_for_user(
    db: impl PgExecutor<'_>,
    user_id: Uuid,
) -> Result<u64, sqlx::Error> {
    let result = sqlx::query_file!("queries/push/invalidate_all_for_user.sql", user_id)
        .execute(db)
        .await?;
    Ok(result.rows_affected())
}

/// Active devices of the user other than `token` (which an upsert would reuse).
pub async fn count_other_active_devices(
    db: impl PgExecutor<'_>,
    user_id: Uuid,
    token: &str,
) -> Result<i64, sqlx::Error> {
    sqlx::query_file_scalar!(
        "queries/push/count_other_active_devices.sql",
        user_id,
        token
    )
    .fetch_one(db)
    .await
}
