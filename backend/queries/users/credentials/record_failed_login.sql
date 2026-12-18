UPDATE auth.users
SET failed_login_attempts = CASE WHEN failed_login_attempts + 1 >= $2 THEN 0
                                 ELSE failed_login_attempts + 1 END,
    locked_until = CASE WHEN failed_login_attempts + 1 >= $2 THEN now() + $3
                        ELSE locked_until END
WHERE id = $1
RETURNING (locked_until IS NOT NULL AND locked_until > now()) AS "locked!"
