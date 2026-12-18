SELECT field.id AS field_id, field.group_id, field.name,
       field.visibility AS "visibility: FieldVisibility"
FROM tasks.custom_fields field
JOIN workspaces.groups work_group ON work_group.id = field.group_id
WHERE work_group.workspace_id = $1 AND field.archived_at IS NULL
ORDER BY field.group_id, field.name
