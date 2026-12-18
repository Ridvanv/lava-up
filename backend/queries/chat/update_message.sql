UPDATE chat.messages SET body = $2, mentions = $3, edited_at = now()
WHERE id = $1 AND deleted_at IS NULL
