UPDATE workspaces.groups
SET name = COALESCE($2, name),
    folder_id = CASE WHEN $3 THEN $4 ELSE folder_id END,
    description = CASE WHEN $5 THEN $6 ELSE description END
WHERE id = $1
