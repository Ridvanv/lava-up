INSERT INTO workspaces.team_members (team_id, user_id, added_by)
VALUES ($1, $2, $3)
ON CONFLICT (team_id, user_id) DO NOTHING
