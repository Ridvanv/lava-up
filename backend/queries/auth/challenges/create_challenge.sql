INSERT INTO auth.login_challenges (user_id, token_hash, client, expires_at)
VALUES ($1, $2, $3, now() + $4::interval)
RETURNING expires_at
