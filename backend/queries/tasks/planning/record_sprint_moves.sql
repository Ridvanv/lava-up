WITH RECURSIVE moved AS (
    SELECT id, id AS root_id, sprint_id AS from_id FROM tasks.tasks WHERE id = ANY($1)
    UNION ALL
    SELECT child.id, moved.root_id, moved.from_id
    FROM tasks.tasks child JOIN moved ON child.parent_task_id = moved.id
)
INSERT INTO tasks.task_activity
    (task_id, kind, actor_id, automation_id, chain_depth, details)
SELECT moved.id, 'sprint_changed', $2, $4, $5,
       jsonb_build_object('from', moved.from_id, 'to', $3::uuid)
       || CASE WHEN moved.id = moved.root_id THEN '{}'::jsonb
               ELSE jsonb_build_object('with_parent', moved.root_id) END
FROM moved
