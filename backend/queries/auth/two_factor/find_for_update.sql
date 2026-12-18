SELECT secret_ciphertext, (enabled_at IS NOT NULL) AS "enabled!", last_used_step
FROM auth.user_two_factor WHERE user_id = $1 FOR UPDATE
