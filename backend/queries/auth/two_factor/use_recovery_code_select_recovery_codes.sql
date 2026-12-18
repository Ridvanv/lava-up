SELECT count(*) AS "remaining!" FROM auth.recovery_codes WHERE user_id = $1 AND used_at IS NULL
