-- The app is open: mark the person online and learn their time zone if they have none yet.
UPDATE auth.users
SET last_seen_at = now(), time_zone = COALESCE(time_zone, $2)
WHERE id = $1
