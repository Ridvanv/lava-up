INSERT INTO tasks.task_activity (task_id, kind, details)
VALUES ($1, $2, $3)
ON CONFLICT (task_id, (details->>'day'), (details->>'offset_days'))
    WHERE kind = 'due_date_reached' DO NOTHING
RETURNING id
