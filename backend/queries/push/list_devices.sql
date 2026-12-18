SELECT id, user_id, platform AS "platform: PushPlatform", token, app_id, device_name,
       created_at, updated_at, last_seen_at, invalidated_at
FROM notifications.push_devices
WHERE user_id = $1
ORDER BY updated_at DESC, id DESC
