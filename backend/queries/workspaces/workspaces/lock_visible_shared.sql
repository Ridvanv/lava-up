SELECT id, name, description, created_at, updated_at, archived_at,
       workspaces.workspace_tag_labels(id) AS "tags!: Json<Vec<TagLabel>>"
FROM workspaces.workspaces workspace
WHERE id = $1
  AND ($3 OR (archived_at IS NULL AND EXISTS (
       SELECT 1 FROM workspaces.workspace_members member
       WHERE member.workspace_id = workspace.id AND member.user_id = $2)))
FOR SHARE
