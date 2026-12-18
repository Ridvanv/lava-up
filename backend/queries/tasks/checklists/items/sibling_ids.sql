SELECT id FROM tasks.task_checklist_items
WHERE checklist_id = $1 AND parent_item_id IS NOT DISTINCT FROM $2
ORDER BY position, id
