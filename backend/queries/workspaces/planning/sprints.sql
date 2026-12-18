-- The sprints behind planning tasks, with their project (group) and space.
SELECT task.id AS "task_id!", sprint.id, sprint.name, sprint.status AS "status: SprintStatus",
       sprint.start_date, sprint.end_date, grp.id AS group_id, grp.name AS group_name,
       space.id AS workspace_id, space.name AS workspace_name
FROM tasks.tasks task
JOIN tasks.sprints sprint ON sprint.id = task.planned_sprint_id
JOIN workspaces.groups grp ON grp.id = sprint.group_id
JOIN workspaces.workspaces space ON space.id = grp.workspace_id
WHERE task.id = ANY($1)
