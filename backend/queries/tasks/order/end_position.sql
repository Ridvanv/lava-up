SELECT coalesce(max(position), 0) + $3 AS "position!" FROM tasks.tasks
WHERE group_id = $1 AND parent_task_id IS NOT DISTINCT FROM $2
