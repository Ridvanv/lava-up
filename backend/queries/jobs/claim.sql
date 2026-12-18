UPDATE ops.jobs
SET attempts = jobs.attempts + 1,
    locked_until = clock_timestamp() + make_interval(secs => $2::float8)
WHERE id IN (
    SELECT id FROM ops.jobs
    WHERE status = 'queued' AND run_at <= clock_timestamp()
      AND (locked_until IS NULL OR locked_until <= clock_timestamp())
    ORDER BY run_at, id
    LIMIT $1
    FOR UPDATE SKIP LOCKED)
RETURNING id, kind AS "kind: JobKind", payload AS "payload: Json<serde_json::Value>",
          attempts, max_attempts
