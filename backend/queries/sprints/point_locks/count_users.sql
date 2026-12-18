SELECT count(*) AS "count!"
FROM auth.users
WHERE id = ANY($1::uuid[])
