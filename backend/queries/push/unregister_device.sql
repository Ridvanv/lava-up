DELETE FROM notifications.push_devices WHERE user_id = $1 AND id = $2 RETURNING id
