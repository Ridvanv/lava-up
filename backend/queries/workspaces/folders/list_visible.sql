SELECT f.id, f.workspace_id, f.name, f.position, f.created_at, f.updated_at, f.archived_at
FROM workspaces.workspace_folders f
WHERE f.workspace_id = $1
  AND CASE WHEN $3 THEN (f.archived_at IS NOT NULL) = $4
           ELSE f.archived_at IS NULL AND EXISTS (
                SELECT 1 FROM workspaces.workspace_members m
                WHERE m.workspace_id = f.workspace_id AND m.user_id = $2)
      END
ORDER BY f.position, f.id
