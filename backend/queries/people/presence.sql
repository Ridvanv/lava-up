-- Everyone active, with a status that has not expired and when they were last seen.
SELECT id AS user_id, display_name,
       CASE WHEN status_expires_at IS NULL OR status_expires_at > now() THEN status_emoji END AS status_emoji,
       CASE WHEN status_expires_at IS NULL OR status_expires_at > now() THEN status_text END AS status_text,
       CASE WHEN status_expires_at IS NULL OR status_expires_at > now() THEN status_expires_at END AS status_expires_at,
       last_seen_at
FROM auth.users
WHERE status = 'active'
ORDER BY lower(display_name), id
