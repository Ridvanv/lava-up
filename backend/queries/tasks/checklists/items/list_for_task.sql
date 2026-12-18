SELECT item.id, item.checklist_id, item.task_id, item.parent_item_id, item.text,
       item.done, item.done_at, item.done_by, item.assignee_id, item.position,
       item.created_at, item.updated_at
FROM tasks.task_checklist_items item
LEFT JOIN tasks.task_checklist_items parent ON parent.id = item.parent_item_id
WHERE item.task_id = $1
ORDER BY item.checklist_id, coalesce(parent.position, item.position),
         item.parent_item_id IS NOT NULL, item.position, item.id
