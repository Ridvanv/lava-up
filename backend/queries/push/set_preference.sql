INSERT INTO notifications.user_push_preferences (user_id, push_enabled, updated_at)
VALUES ($1, $2, clock_timestamp())
ON CONFLICT (user_id) DO UPDATE
SET push_enabled = EXCLUDED.push_enabled, updated_at = clock_timestamp()
RETURNING user_id, push_enabled, updated_at
