INSERT INTO tasks.recurrence_series (workspace_id, group_id, latest_task_id, mode, unit, every,
                               weekdays, month_day, ends_on, max_occurrences,
                               copy_subtasks, created_by)
VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12)
RETURNING id
