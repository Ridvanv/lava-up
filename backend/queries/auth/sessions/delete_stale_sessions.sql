DELETE FROM auth.sessions WHERE id IN (
SELECT id FROM auth.sessions
WHERE refresh_expires_at < now() - $1::interval
LIMIT $2)
