INSERT INTO tasks.comment_mentions (comment_id, user_id)
SELECT $1, account.id FROM auth.users account
WHERE account.id = ANY($3)
  AND (EXISTS (SELECT 1 FROM workspaces.group_members member
               WHERE member.group_id = $2 AND member.user_id = account.id)
       OR (account.role = 'admin' AND account.status = 'active'))
