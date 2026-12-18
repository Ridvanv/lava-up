INSERT INTO workspaces.groups (workspace_id, folder_id, name, key, description, created_by)
VALUES ($1, $2, $3, $4, $5, $6) RETURNING id
