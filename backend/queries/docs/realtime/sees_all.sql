SELECT EXISTS (SELECT 1 FROM auth.users WHERE id = $1 AND role = 'admin')
