SELECT id, email, display_name, role AS "role: Role",
       status AS "status: UserStatus", created_at
FROM auth.users WHERE id = $1
FOR UPDATE
