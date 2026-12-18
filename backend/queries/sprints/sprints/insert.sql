INSERT INTO tasks.sprints (group_id, name, goal, start_date, end_date, lead_id, created_by)
VALUES ($1, $2, $3, $4, $5, $6, $7) RETURNING id
