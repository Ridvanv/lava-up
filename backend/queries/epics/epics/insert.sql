INSERT INTO tasks.epics (group_id, name, description, color, start_date, target_date, created_by)
VALUES ($1, $2, $3, $4, $5, $6, $7) RETURNING id
