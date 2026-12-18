INSERT INTO workspaces.time_off (id, user_id, start_date, end_date, kind, note, created_by)
VALUES ($1, $2, $3, $4, $5, $6, $7)
RETURNING id, user_id, start_date, end_date, kind AS "kind!: TimeOffKind", note
