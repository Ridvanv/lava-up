SELECT wanted.group_key AS "group_key!", wanted.number AS "number!", task.id AS task_id
FROM unnest($2::text[], $3::int[]) AS wanted(group_key, number)
JOIN workspaces.groups work_group
     ON work_group.workspace_id = $1 AND work_group.key = wanted.group_key
JOIN tasks.tasks task ON task.group_id = work_group.id AND task.number = wanted.number
WHERE tasks.task_is_visible(task.id, $4, $5)
