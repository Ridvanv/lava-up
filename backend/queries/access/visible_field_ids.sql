SELECT field.id FROM tasks.custom_fields field
JOIN workspaces.groups work_group ON work_group.id = field.group_id
WHERE work_group.workspace_id = $1 AND field.archived_at IS NULL
  AND ($2::boolean OR field.visibility <> 'manager'::tasks.field_visibility)
