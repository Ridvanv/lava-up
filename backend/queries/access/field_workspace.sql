SELECT work_group.workspace_id FROM tasks.custom_fields field
JOIN workspaces.groups work_group ON work_group.id = field.group_id
WHERE field.id = $1
