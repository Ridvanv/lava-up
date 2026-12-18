SELECT member.user_id, account.display_name, member.weekly_capacity_minutes, member.work_days
FROM workspaces.workspace_members member
JOIN auth.users account ON account.id = member.user_id
WHERE member.workspace_id = $1 AND account.status <> 'deactivated'
ORDER BY lower(account.display_name), member.user_id
