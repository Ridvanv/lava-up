SELECT id, password_hash, status AS "status: UserStatus",
       (locked_until IS NOT NULL AND locked_until > now()) AS "is_locked!"
FROM auth.users WHERE email = $1
