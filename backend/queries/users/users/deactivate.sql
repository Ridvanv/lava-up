UPDATE auth.users SET status = 'deactivated'
WHERE id = $1
RETURNING id, email, display_name, role AS "role: Role",
          status AS "status: UserStatus", created_at
