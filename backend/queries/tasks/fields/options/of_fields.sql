SELECT id, field_id, name, color, position FROM tasks.custom_field_options
WHERE field_id = ANY($1) ORDER BY field_id, position, id
