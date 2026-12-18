UPDATE auth.sessions SET revoked_at = now() WHERE family_id = $1 AND revoked_at IS NULL
RETURNING token_hash
