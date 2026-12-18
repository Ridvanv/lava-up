INSERT INTO tasks.task_links (workspace_id, source_task_id, target_task_id, kind, created_by)
VALUES ($1, $2, $3, $4, $5) RETURNING id
