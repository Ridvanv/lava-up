SELECT token_hash FROM auth.sessions
WHERE user_id = $1 AND revoked_at IS NULL AND expires_at > now()
