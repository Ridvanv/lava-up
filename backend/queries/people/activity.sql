-- What a person changed lately, newest first, on tasks the viewer can see. Status and
-- people ids in the details come with their names so clients can write the line.
SELECT activity.id, activity.kind AS "kind: ActivityKind", activity.occurred_at, activity.details,
       task.id AS task_id, work_group.key || '-' || task.number AS "task_key!", task.title AS task_title,
       task.parent_task_id IS NOT NULL AS "is_subtask!",
       work_group.name AS list_name, space.name AS space_name,
       from_status.name AS "from_status_name?", from_status.color AS "from_status_color?",
       to_status.name AS "to_status_name?", to_status.color AS "to_status_color?",
       other.display_name AS "person_name?"
FROM tasks.task_activity activity
JOIN tasks.tasks task ON task.id = activity.task_id AND task.archived_at IS NULL
JOIN workspaces.groups work_group ON work_group.id = task.group_id AND work_group.archived_at IS NULL
JOIN workspaces.workspaces space ON space.id = task.workspace_id AND space.archived_at IS NULL
LEFT JOIN workspaces.statuses from_status
       ON activity.kind = 'status_changed' AND from_status.id::text = activity.details->>'from'
LEFT JOIN workspaces.statuses to_status
       ON activity.kind = 'status_changed' AND to_status.id::text = activity.details->>'to'
LEFT JOIN auth.users other ON other.id::text = activity.details->>'user_id'
WHERE activity.actor_id = $1
  AND activity.chain_depth = 0
  AND ($3 OR EXISTS (SELECT 1 FROM workspaces.group_members member
                     WHERE member.group_id = task.group_id AND member.user_id = $4))
  AND ($5::uuid IS NULL OR activity.id < $5)
ORDER BY activity.id DESC
LIMIT $2
