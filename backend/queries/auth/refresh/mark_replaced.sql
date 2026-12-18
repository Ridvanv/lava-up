UPDATE auth.sessions SET revoked_at = now(), replaced_by = $2 WHERE id = $1
RETURNING token_hash
