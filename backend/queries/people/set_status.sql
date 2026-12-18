UPDATE auth.users
SET status_emoji = $2, status_text = $3, status_expires_at = $4
WHERE id = $1
