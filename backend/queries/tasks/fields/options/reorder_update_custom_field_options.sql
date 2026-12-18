UPDATE tasks.custom_field_options SET position = ordered.position
FROM unnest($2::uuid[]) WITH ORDINALITY AS ordered(id, position)
WHERE custom_field_options.id = ordered.id AND custom_field_options.field_id = $1
