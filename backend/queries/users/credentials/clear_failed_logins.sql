UPDATE auth.users SET failed_login_attempts = 0, locked_until = NULL
WHERE id = $1 AND (failed_login_attempts <> 0 OR locked_until IS NOT NULL)
