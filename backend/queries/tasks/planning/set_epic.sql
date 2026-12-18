WITH RECURSIVE subtree AS (
    SELECT id, epic_id AS from_id FROM tasks.tasks WHERE id = $1
    UNION ALL
    SELECT child.id, subtree.from_id
    FROM tasks.tasks child JOIN subtree ON child.parent_task_id = subtree.id
),
recorded AS (
    INSERT INTO tasks.task_activity
        (task_id, kind, actor_id, automation_id, chain_depth, details)
    SELECT subtree.id, 'epic_changed', $3, $4, $5,
           jsonb_build_object('from', subtree.from_id, 'to', $2::uuid)
           || CASE WHEN subtree.id = $1 THEN '{}'::jsonb
                   ELSE jsonb_build_object('with_parent', $1::uuid) END
    FROM subtree
)
UPDATE tasks.tasks SET epic_id = $2 WHERE id = $1 AND parent_task_id IS NULL
