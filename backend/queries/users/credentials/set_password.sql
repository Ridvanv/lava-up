UPDATE auth.users SET password_hash = $2, password_changed_at = now(),
                 failed_login_attempts = 0, locked_until = NULL
WHERE id = $1 AND status = 'active'
RETURNING email
