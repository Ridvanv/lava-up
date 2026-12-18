-- `$4`: whether to set the description to `$5` (null clears it).
UPDATE workspaces.teams
SET name = coalesce($2, name),
    color = coalesce($3, color),
    description = CASE WHEN $4 THEN $5 ELSE description END
WHERE id = $1
