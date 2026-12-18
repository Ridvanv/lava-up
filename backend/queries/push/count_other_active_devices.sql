SELECT count(*) AS "count!"
FROM notifications.push_devices
WHERE user_id = $1 AND token <> $2 AND invalidated_at IS NULL
