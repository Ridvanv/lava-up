SELECT id, workspace_id, name, position, created_at, updated_at, archived_at
FROM workspaces.workspace_folders WHERE id = $1 FOR UPDATE
