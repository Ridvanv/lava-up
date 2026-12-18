UPDATE auth.sessions SET revoked_at = now()
WHERE user_id = $1 AND revoked_at IS NULL
  AND ($2::uuid IS NULL OR family_id <> $2)
RETURNING token_hash
