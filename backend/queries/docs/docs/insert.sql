INSERT INTO docs.docs (workspace_id, group_id, sprint_id, folder_id, name, created_by)
VALUES ($1, $2, $3, $4, $5, $6) RETURNING id
