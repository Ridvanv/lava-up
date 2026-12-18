UPDATE workspaces.workspaces SET archived_at = CASE WHEN $2 THEN now() ELSE NULL END
WHERE id = $1
RETURNING id, name, description, created_at, updated_at, archived_at,
          workspaces.workspace_tag_labels(id) AS "tags!: Json<Vec<TagLabel>>"
