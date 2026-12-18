DELETE FROM auth.login_challenges WHERE id IN (
SELECT id FROM auth.login_challenges WHERE expires_at < now() - interval '1 day' LIMIT $1)
