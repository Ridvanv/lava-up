WITH locked AS (SELECT id FROM workspaces.workspaces WHERE id = $1 FOR UPDATE)
SELECT coalesce(sum(file.size_bytes), 0)::bigint AS "used!"
FROM locked LEFT JOIN tasks.attachments file ON file.workspace_id = locked.id
