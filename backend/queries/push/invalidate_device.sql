UPDATE notifications.push_devices SET invalidated_at = clock_timestamp(), updated_at = clock_timestamp() WHERE id = $1 AND invalidated_at IS NULL
