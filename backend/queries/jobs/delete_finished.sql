DELETE FROM ops.jobs
WHERE id IN (SELECT id FROM ops.jobs
             WHERE status <> 'queued' AND finished_at < $1
             ORDER BY finished_at
             LIMIT $2)
