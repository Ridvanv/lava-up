SELECT workspace.time_zone
FROM workspaces.groups work_group
JOIN workspaces.workspaces workspace ON workspace.id = work_group.workspace_id
WHERE work_group.id = $1
