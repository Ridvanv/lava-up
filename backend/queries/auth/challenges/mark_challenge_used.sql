UPDATE auth.login_challenges SET used_at = now() WHERE id = $1
