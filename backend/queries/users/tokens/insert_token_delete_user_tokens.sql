DELETE FROM auth.user_tokens WHERE user_id = $1 AND purpose = $2 AND used_at IS NULL
