SELECT id, kind AS "kind!: ChannelKind", workspace_id, name, topic, is_private, created_by, archived_at
FROM chat.channels WHERE id = $1
