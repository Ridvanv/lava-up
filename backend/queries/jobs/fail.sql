UPDATE ops.jobs
SET status = CASE WHEN attempts >= max_attempts THEN 'failed'::ops.job_status
                  ELSE 'queued'::ops.job_status END,
    finished_at = CASE WHEN attempts >= max_attempts THEN clock_timestamp() END,
    run_at = clock_timestamp() + make_interval(secs => $3::float8),
    locked_until = NULL,
    last_error = $2
WHERE id = $1
