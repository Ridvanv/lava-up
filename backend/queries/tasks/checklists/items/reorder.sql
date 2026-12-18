UPDATE tasks.task_checklist_items SET position = ordered.position
FROM unnest($2::uuid[]) WITH ORDINALITY AS ordered(id, position)
WHERE task_checklist_items.id = ordered.id
  AND task_checklist_items.checklist_id = $1
