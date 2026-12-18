SELECT member.team_id, account.id AS user_id, account.email, account.display_name,
       account.status AS "status: UserStatus"
FROM workspaces.team_members member
JOIN auth.users account ON account.id = member.user_id
WHERE member.team_id = ANY($1)
ORDER BY lower(account.display_name), account.id
