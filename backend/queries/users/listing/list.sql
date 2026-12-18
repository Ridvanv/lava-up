SELECT id, email, display_name, role AS "role: Role",
       status AS "status: UserStatus", created_at
FROM auth.users
WHERE ($1::uuid IS NULL OR id > $1)
  AND ($2::auth.user_status IS NULL OR status = $2)
  AND ($3::auth.user_role IS NULL OR role = $3)
ORDER BY id
LIMIT $4
