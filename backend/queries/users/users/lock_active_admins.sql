SELECT id FROM auth.users WHERE role = 'admin' AND status = 'active'
ORDER BY id
FOR UPDATE
