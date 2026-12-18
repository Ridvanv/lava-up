WITH map AS (SELECT * FROM unnest($1::uuid[], $2::uuid[]) AS m(old_id, new_id))
INSERT INTO tasks.task_activity (task_id, kind, actor_id, details)
SELECT map.new_id, 'created', NULL, jsonb_build_object('copied_from', map.old_id)
FROM map
