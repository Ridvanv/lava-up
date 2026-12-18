SELECT EXISTS (
    SELECT 1 FROM chat.channels channel
    WHERE channel.id = $1 AND channel.archived_at IS NULL
      AND CASE WHEN channel.kind = 'direct' OR channel.is_private THEN EXISTS (
                    SELECT 1 FROM chat.channel_members member
                    WHERE member.channel_id = channel.id AND member.user_id = $2)
               WHEN channel.workspace_id IS NULL THEN true
               ELSE $3 OR EXISTS (
                    SELECT 1 FROM workspaces.workspace_members member
                    WHERE member.workspace_id = channel.workspace_id AND member.user_id = $2)
          END
) AS "visible!"
