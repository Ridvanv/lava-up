SELECT updated_at FROM tasks.task_field_values WHERE task_id = $1 AND field_id = $2
UNION ALL
SELECT max(updated_at) AS updated_at
FROM tasks.task_field_labels WHERE task_id = $1 AND field_id = $2
HAVING count(*) > 0
LIMIT 1
