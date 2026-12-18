INSERT INTO workspaces.workspace_folders (workspace_id, name, position, created_by)
VALUES ($1, $2, $3, $4) RETURNING id
