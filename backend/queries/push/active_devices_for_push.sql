SELECT d.id, d.user_id, d.platform AS "platform: PushPlatform", d.token, d.app_id,
       d.device_name, d.created_at, d.updated_at, d.last_seen_at, d.invalidated_at
FROM notifications.push_devices d
JOIN notifications.user_push_preferences p ON p.user_id = d.user_id
WHERE d.user_id = $1 AND d.invalidated_at IS NULL AND p.push_enabled = true
