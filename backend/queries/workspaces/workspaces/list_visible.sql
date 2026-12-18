SELECT id, name, description, created_at, updated_at, archived_at,
       workspaces.workspace_tag_labels(id) AS "tags!: Json<Vec<TagLabel>>"
FROM workspaces.workspaces workspace
WHERE ($1::uuid IS NULL OR id > $1)
  AND CASE WHEN $3
           THEN (archived_at IS NOT NULL) = $4
           ELSE archived_at IS NULL AND EXISTS (
                SELECT 1 FROM workspaces.workspace_members member
                WHERE member.workspace_id = workspace.id AND member.user_id = $2)
      END
ORDER BY id
LIMIT $5
