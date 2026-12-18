SELECT EXISTS (SELECT 1 FROM auth.user_two_factor
WHERE user_id = $1 AND enabled_at IS NOT NULL) AS "enabled!"
