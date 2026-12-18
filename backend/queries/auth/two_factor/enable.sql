UPDATE auth.user_two_factor SET enabled_at = now(), last_used_step = $2
WHERE user_id = $1 AND enabled_at IS NULL
