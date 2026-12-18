SELECT id, checklist_id, task_id, parent_item_id, text, done, done_at, done_by,
       assignee_id, position, created_at, updated_at
FROM tasks.task_checklist_items WHERE id = $1
