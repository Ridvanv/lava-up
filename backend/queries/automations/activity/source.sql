SELECT activity.id, activity.task_id, task.group_id, task.workspace_id,
       activity.kind AS "kind: ActivityKind", activity.details,
       activity.occurred_at, activity.chain_depth, activity.automation_id
FROM tasks.task_activity activity
JOIN tasks.tasks task ON task.id = activity.task_id
WHERE activity.id = $1
