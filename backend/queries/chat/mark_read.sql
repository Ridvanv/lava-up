INSERT INTO chat.channel_members (channel_id, user_id, last_read_at) VALUES ($1, $2, now())
ON CONFLICT (channel_id, user_id) DO UPDATE SET last_read_at = now()
