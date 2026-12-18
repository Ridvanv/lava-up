-- How many of `$1` are not active projects.
SELECT count(*) AS "count!"
FROM unnest($1::uuid[]) AS wanted(id)
WHERE NOT EXISTS (
    SELECT 1 FROM workspaces.groups grp WHERE grp.id = wanted.id AND grp.archived_at IS NULL
)
