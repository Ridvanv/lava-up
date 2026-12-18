SELECT id AS user_id, display_name FROM auth.users
WHERE status = 'active'
ORDER BY lower(display_name), id
