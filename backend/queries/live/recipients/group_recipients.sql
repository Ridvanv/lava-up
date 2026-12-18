SELECT member.user_id FROM workspaces.group_members member
JOIN auth.users account ON account.id = member.user_id
WHERE member.group_id = $1 AND account.status = 'active'
ORDER BY member.user_id
