UPDATE workspaces.workspace_folders SET name = COALESCE($2, name), position = COALESCE($3, position) WHERE id = $1
