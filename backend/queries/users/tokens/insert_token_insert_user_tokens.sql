INSERT INTO auth.user_tokens (user_id, purpose, token_hash, expires_at)
VALUES ($1, $2, $3, now() + $4)
