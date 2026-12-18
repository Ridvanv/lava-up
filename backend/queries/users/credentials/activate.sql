UPDATE auth.users SET password_hash = $2, status = 'active', password_changed_at = now()
WHERE id = $1 AND status = 'invited'
RETURNING email
