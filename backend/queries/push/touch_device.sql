UPDATE notifications.push_devices SET last_seen_at = clock_timestamp(), updated_at = clock_timestamp() WHERE id = $1
