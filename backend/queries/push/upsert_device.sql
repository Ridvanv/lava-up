INSERT INTO notifications.push_devices (user_id, platform, token, app_id, device_name)
VALUES ($1, $2, $3, $4, $5)
-- The token moves to the registering account (see the push_devices UNIQUE (token)).
ON CONFLICT (token) DO UPDATE
SET user_id = EXCLUDED.user_id,
    platform = EXCLUDED.platform,
    app_id = EXCLUDED.app_id,
    device_name = EXCLUDED.device_name,
    updated_at = clock_timestamp(),
    last_seen_at = clock_timestamp(),
    invalidated_at = NULL
RETURNING id, user_id, platform AS "platform: PushPlatform", token, app_id, device_name,
          created_at, updated_at, last_seen_at, invalidated_at
