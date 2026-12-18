DELETE FROM auth.user_tokens WHERE id IN (
SELECT id FROM auth.user_tokens
WHERE expires_at < now() - interval '1 day' OR used_at < now() - interval '1 day'
LIMIT $1)
