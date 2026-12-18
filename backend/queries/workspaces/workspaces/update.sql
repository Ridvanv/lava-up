UPDATE workspaces.workspaces
SET name = COALESCE($2, name),
    description = CASE WHEN $3 THEN $4 ELSE description END
WHERE id = $1
RETURNING id, name, description, created_at, updated_at, archived_at,
          workspaces.workspace_tag_labels(id) AS "tags!: Json<Vec<TagLabel>>"
