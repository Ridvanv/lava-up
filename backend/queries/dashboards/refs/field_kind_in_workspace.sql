SELECT field.kind::text AS "kind!"
FROM tasks.custom_fields field
JOIN workspaces.groups work_group ON work_group.id = field.group_id
WHERE field.id = $1 AND work_group.workspace_id = $2 AND field.archived_at IS NULL
