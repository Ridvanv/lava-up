WITH deadline AS (SELECT COALESCE($9::timestamptz, now() + $10::interval) AS family_end)
INSERT INTO auth.sessions (family_id, user_id, token_hash, csrf_token_hash, refresh_token_hash,
                      ip_address, user_agent, expires_at, refresh_expires_at,
                      family_expires_at, client)
SELECT $1, $2, $3, $4, $5, $6, $7,
       LEAST(now() + $8::interval, family_end),
       LEAST(now() + $11::interval, family_end),
       family_end, $12
FROM deadline
RETURNING id, expires_at, refresh_expires_at
