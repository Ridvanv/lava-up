INSERT INTO tasks.custom_field_options (field_id, field_kind, name, color, position)
VALUES ($1, $2, $3, $4,
        (SELECT coalesce(max(position), 0) + 1 FROM tasks.custom_field_options
         WHERE field_id = $1))
RETURNING id
