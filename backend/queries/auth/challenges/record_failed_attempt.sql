UPDATE auth.login_challenges
SET attempts = attempts + 1,
    used_at = CASE WHEN attempts + 1 >= $2 THEN now() ELSE used_at END
WHERE id = $1
