UPDATE tasks.custom_field_options SET name = COALESCE($2, name), color = COALESCE($3, color)
WHERE id = $1
