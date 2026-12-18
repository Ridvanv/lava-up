UPDATE auth.users
SET status = CASE WHEN password_hash IS NULL THEN 'invited'::auth.user_status
                  ELSE 'active'::auth.user_status END,
    failed_login_attempts = 0,
    locked_until = NULL
WHERE id = $1 AND status = 'deactivated'
RETURNING id, email, display_name, role AS "role: Role",
          status AS "status: UserStatus", created_at
