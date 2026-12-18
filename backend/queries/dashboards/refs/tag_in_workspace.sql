SELECT EXISTS (SELECT 1 FROM workspaces.tags tag WHERE tag.id = $1 AND tag.workspace_id = $2)
