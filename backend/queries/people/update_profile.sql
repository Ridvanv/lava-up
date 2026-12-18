-- Only the fields sent change ($2/$4: whether to set description/time zone).
UPDATE auth.users
SET description = CASE WHEN $2 THEN $3 ELSE description END,
    time_zone = CASE WHEN $4 THEN $5 ELSE time_zone END
WHERE id = $1
