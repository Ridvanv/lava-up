DELETE FROM auth.user_two_factor WHERE user_id = $1 RETURNING (enabled_at IS NOT NULL) AS "enabled!"
