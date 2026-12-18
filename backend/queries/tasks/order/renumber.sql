UPDATE tasks.tasks SET position = numbered.rank * $4
FROM (SELECT id, row_number() OVER (ORDER BY position, id) AS rank FROM tasks.tasks
      WHERE group_id = $1 AND parent_task_id IS NOT DISTINCT FROM $2 AND id <> $3)
     AS numbered
WHERE tasks.id = numbered.id
