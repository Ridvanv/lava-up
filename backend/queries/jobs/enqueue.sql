INSERT INTO ops.jobs (kind, payload, unique_key, run_at)
VALUES ($1, $2, $3, COALESCE($4::timestamptz, clock_timestamp()))
ON CONFLICT (unique_key) DO NOTHING
