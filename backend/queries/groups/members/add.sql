-- A direct add; someone who was only in through a team becomes a direct member.
INSERT INTO workspaces.group_members (group_id, workspace_id, user_id, added_by)
VALUES ($1, $2, $3, $4)
ON CONFLICT (group_id, user_id) DO UPDATE SET direct = true
WHERE NOT workspaces.group_members.direct
