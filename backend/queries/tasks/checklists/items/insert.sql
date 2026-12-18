INSERT INTO tasks.task_checklist_items
    (checklist_id, task_id, group_id, parent_item_id, text, assignee_id, position,
     created_by)
VALUES ($1, $2, $3, $4, $5, $6,
        (SELECT coalesce(max(position), 0) + 1 FROM tasks.task_checklist_items
         WHERE checklist_id = $1 AND parent_item_id IS NOT DISTINCT FROM $4),
        $7)
RETURNING id
