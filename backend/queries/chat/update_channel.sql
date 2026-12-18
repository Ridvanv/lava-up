UPDATE chat.channels SET name = $2, topic = $3, updated_at = now() WHERE id = $1
