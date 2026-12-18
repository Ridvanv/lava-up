WITH map AS (SELECT * FROM unnest($1::uuid[], $2::uuid[]) AS m(old_id, new_id))
INSERT INTO tasks.task_checklists (task_id, name, position, created_by)
SELECT map.new_id, checklist.name, checklist.position, checklist.created_by
FROM tasks.task_checklists checklist JOIN map ON map.old_id = checklist.task_id
