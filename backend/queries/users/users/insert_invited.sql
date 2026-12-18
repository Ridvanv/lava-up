INSERT INTO auth.users (email, display_name, role, status)
VALUES ($1, $2, $3, 'invited')
RETURNING id, email, display_name, role AS "role: Role",
          status AS "status: UserStatus", created_at
