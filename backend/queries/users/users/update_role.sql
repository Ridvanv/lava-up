UPDATE auth.users SET role = $2
WHERE id = $1
RETURNING id, email, display_name, role AS "role: Role",
          status AS "status: UserStatus", created_at
