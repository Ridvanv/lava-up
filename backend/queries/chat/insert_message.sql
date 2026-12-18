INSERT INTO chat.messages (id, channel_id, author_id, parent_id, body, mentions)
VALUES ($1, $2, $3, $4, $5, $6)
