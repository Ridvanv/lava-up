SELECT channel.id, channel.kind AS "kind!: ChannelKind", channel.workspace_id,
       space.name AS "workspace_name?", channel.name, channel.topic, channel.is_private,
       channel.created_by, channel.created_at,
       mine.user_id IS NOT NULL AS "joined!",
       latest.created_at AS "last_message_at?",
       COALESCE(unread.total, 0) AS "unread_count!",
       other.id AS "direct_user_id?", other.display_name AS "direct_user_name?"
FROM chat.channels channel
LEFT JOIN workspaces.workspaces space ON space.id = channel.workspace_id
LEFT JOIN chat.channel_members mine ON mine.channel_id = channel.id AND mine.user_id = $1
LEFT JOIN LATERAL (
    SELECT max(message.created_at) AS created_at FROM chat.messages message
    WHERE message.channel_id = channel.id AND message.deleted_at IS NULL
) latest ON true
LEFT JOIN LATERAL (
    SELECT count(*) AS total FROM chat.messages message
    WHERE mine.user_id IS NOT NULL AND message.channel_id = channel.id
      AND message.deleted_at IS NULL AND message.created_at > mine.last_read_at
      AND message.author_id IS DISTINCT FROM $1
) unread ON true
LEFT JOIN LATERAL (
    SELECT account.id, account.display_name FROM chat.channel_members member
    JOIN auth.users account ON account.id = member.user_id
    WHERE channel.kind = 'direct' AND member.channel_id = channel.id AND member.user_id <> $1
    LIMIT 1
) other ON true
WHERE channel.archived_at IS NULL
  AND CASE WHEN channel.kind = 'direct' OR channel.is_private THEN mine.user_id IS NOT NULL
           WHEN channel.workspace_id IS NULL THEN true
           ELSE space.archived_at IS NULL AND ($2 OR EXISTS (
                SELECT 1 FROM workspaces.workspace_members member
                WHERE member.workspace_id = channel.workspace_id AND member.user_id = $1))
      END
ORDER BY channel.kind, lower(COALESCE(channel.name, other.display_name)), channel.id
