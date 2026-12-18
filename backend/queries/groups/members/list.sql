SELECT account.id AS user_id, account.email, account.display_name,
       account.role AS "role: Role", account.status AS "status: UserStatus",
       member.added_at, member.direct,
       array(SELECT link.team_id
             FROM workspaces.group_teams link
             JOIN workspaces.team_members team_member ON team_member.team_id = link.team_id
             WHERE link.group_id = member.group_id AND team_member.user_id = member.user_id
             ORDER BY link.team_id) AS "team_ids!"
FROM workspaces.group_members member
JOIN auth.users account ON account.id = member.user_id
WHERE member.group_id = $1
  AND ($2::uuid IS NULL OR member.user_id > $2)
ORDER BY member.user_id
LIMIT $3
