INSERT INTO tasks.tasks (group_id, workspace_id, number, parent_task_id, title, description,
                   kind, status_id, priority, start_date, due_date, position, created_by,
                   story_points)
VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14) RETURNING id
