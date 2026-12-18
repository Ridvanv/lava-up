SELECT workspace_role AS "workspace_role: WorkspaceRole"
FROM workspaces.workspace_members
WHERE workspace_id = $1 AND user_id = $2
