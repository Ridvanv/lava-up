UPDATE notifications.notifications SET read_at = COALESCE(read_at, clock_timestamp())
WHERE user_id = $1 AND id = $2 RETURNING id
