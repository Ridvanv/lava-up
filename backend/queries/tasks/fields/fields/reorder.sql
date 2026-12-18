UPDATE tasks.custom_fields SET position = ordered.position
FROM unnest($2::uuid[]) WITH ORDINALITY AS ordered(id, position)
WHERE custom_fields.id = ordered.id AND custom_fields.group_id = $1
