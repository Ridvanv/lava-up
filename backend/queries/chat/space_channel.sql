SELECT channel.id FROM chat.channels channel
WHERE channel.workspace_id = $1 AND channel.is_default AND channel.archived_at IS NULL
