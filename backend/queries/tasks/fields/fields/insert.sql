INSERT INTO tasks.custom_fields (group_id, name, kind, position, created_by)
VALUES ($1, $2, $3,
        (SELECT coalesce(max(position), 0) + 1 FROM tasks.custom_fields WHERE group_id = $1),
        $4)
RETURNING id
