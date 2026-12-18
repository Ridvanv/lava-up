INSERT INTO tasks.work_notes (task_id, status_id, status_name, author_id, body)
VALUES ($1, $2, $3, $4, $5)
RETURNING id
