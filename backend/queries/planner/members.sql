SELECT account.id AS user_id, account.display_name,
       COALESCE(member.weekly_capacity_minutes, 2400) AS "weekly_capacity_minutes!",
       COALESCE(member.work_days, 31::smallint) AS "work_days!"
FROM auth.users account
LEFT JOIN workspaces.workspace_members member
  ON member.user_id = account.id AND member.workspace_id = $1
WHERE account.status = 'active'
ORDER BY lower(account.display_name), account.id
