INSERT INTO auth.user_two_factor (user_id, secret_ciphertext) VALUES ($1, $2)
ON CONFLICT (user_id) DO UPDATE
    SET secret_ciphertext = EXCLUDED.secret_ciphertext, created_at = now()
    WHERE user_two_factor.enabled_at IS NULL
RETURNING user_id
