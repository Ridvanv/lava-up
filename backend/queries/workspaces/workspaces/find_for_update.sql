SELECT id, name, description, created_at, updated_at, archived_at,
       workspaces.workspace_tag_labels(id) AS "tags!: Json<Vec<TagLabel>>"
FROM workspaces.workspaces WHERE id = $1 FOR UPDATE
