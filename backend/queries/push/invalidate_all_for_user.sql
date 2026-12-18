UPDATE notifications.push_devices SET invalidated_at = clock_timestamp(), updated_at = clock_timestamp() WHERE user_id = $1 AND invalidated_at IS NULL
