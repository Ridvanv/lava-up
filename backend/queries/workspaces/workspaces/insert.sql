INSERT INTO workspaces.workspaces (name, description, created_by) VALUES ($1, $2, $3)
RETURNING id, name, description, created_at, updated_at, archived_at,
          workspaces.workspace_tag_labels(id) AS "tags!: Json<Vec<TagLabel>>"
