INSERT INTO workspaces.group_teams (group_id, workspace_id, team_id, added_by)
VALUES ($1, $2, $3, $4)
ON CONFLICT (group_id, team_id) DO NOTHING
