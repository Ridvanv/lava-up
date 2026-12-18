-- Takes a team off every list (first, so its people leave those lists while it still has them).
DELETE FROM workspaces.group_teams WHERE team_id = $1
