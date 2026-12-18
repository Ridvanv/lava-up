UPDATE notifications.notifications SET read_at = clock_timestamp()
WHERE user_id = $1 AND read_at IS NULL
