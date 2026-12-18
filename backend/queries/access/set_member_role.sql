UPDATE workspaces.workspace_members SET workspace_role = $3
WHERE workspace_id = $1 AND user_id = $2
