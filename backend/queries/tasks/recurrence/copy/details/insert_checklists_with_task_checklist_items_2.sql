WITH map AS (SELECT * FROM unnest($1::uuid[], $2::uuid[]) AS m(old_id, new_id))
INSERT INTO tasks.task_checklist_items (checklist_id, task_id, group_id, parent_item_id, text,
                                  done, done_at, done_by, assignee_id, position, created_by)
SELECT new_checklist.id, map.new_id, $3, new_parent.id, item.text, false, NULL, NULL,
       CASE WHEN EXISTS (SELECT 1 FROM workspaces.group_members member
                         WHERE member.group_id = $3 AND member.user_id = item.assignee_id)
            THEN item.assignee_id END,
       item.position, item.created_by
FROM tasks.task_checklist_items item
JOIN tasks.task_checklists old_checklist ON old_checklist.id = item.checklist_id
JOIN map ON map.old_id = item.task_id
JOIN tasks.task_checklists new_checklist
     ON new_checklist.task_id = map.new_id AND new_checklist.position = old_checklist.position
JOIN tasks.task_checklist_items old_parent ON old_parent.id = item.parent_item_id
JOIN tasks.task_checklist_items new_parent
     ON new_parent.checklist_id = new_checklist.id
    AND new_parent.position = old_parent.position
    AND new_parent.parent_item_id IS NULL
WHERE item.parent_item_id IS NOT NULL
