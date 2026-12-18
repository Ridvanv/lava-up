UPDATE ops.jobs SET status = 'succeeded', finished_at = clock_timestamp(),
                locked_until = NULL, last_error = NULL
WHERE id = $1
