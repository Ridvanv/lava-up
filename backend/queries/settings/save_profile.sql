INSERT INTO ops.instance_profile (singleton, name, color, updated_by)
VALUES (true, $1, $2, $3)
ON CONFLICT (singleton) DO UPDATE
SET name = EXCLUDED.name, color = EXCLUDED.color, updated_by = EXCLUDED.updated_by, updated_at = now()
RETURNING name, color, updated_at
