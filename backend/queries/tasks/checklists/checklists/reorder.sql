UPDATE tasks.task_checklists SET position = ordered.position
FROM unnest($2::uuid[]) WITH ORDINALITY AS ordered(id, position)
WHERE task_checklists.id = ordered.id AND task_checklists.task_id = $1
