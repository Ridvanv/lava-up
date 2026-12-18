UPDATE workspaces.workspace_members SET weekly_capacity_minutes = $3
WHERE workspace_id = $1 AND user_id = $2
