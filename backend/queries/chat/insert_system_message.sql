INSERT INTO chat.messages (id, channel_id, author_id, body, mentions, is_system)
VALUES ($1, $2, NULL, $3, $4, true)
