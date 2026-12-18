WITH map AS (SELECT * FROM unnest($1::uuid[], $2::uuid[]) AS m(old_id, new_id))
INSERT INTO tasks.task_tags (task_id, workspace_id, tag_id, added_by)
SELECT map.new_id, $3, tag.tag_id, tag.added_by
FROM tasks.task_tags tag JOIN map ON map.old_id = tag.task_id
