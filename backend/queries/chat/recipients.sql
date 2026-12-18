SELECT account.id FROM chat.channels channel
JOIN auth.users account ON account.status = 'active'
WHERE channel.id = $1
  AND CASE WHEN channel.kind = 'direct' OR channel.is_private THEN EXISTS (
                SELECT 1 FROM chat.channel_members member
                WHERE member.channel_id = channel.id AND member.user_id = account.id)
           WHEN channel.workspace_id IS NULL THEN true
           ELSE account.role = 'admin' OR EXISTS (
                SELECT 1 FROM workspaces.workspace_members member
                WHERE member.workspace_id = channel.workspace_id AND member.user_id = account.id)
      END
ORDER BY account.id
