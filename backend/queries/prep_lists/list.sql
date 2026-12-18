-- Prep lists by name (all, or only `$1`), with the active projects that use them by default.
SELECT prep.id, prep.name, prep.steps AS "steps!", prep.updated_at,
       coalesce(
           array_agg(link.group_id ORDER BY lower(grp.name)) FILTER (WHERE grp.id IS NOT NULL),
           '{}'
       ) AS "project_ids!"
FROM workspaces.prep_lists prep
LEFT JOIN workspaces.prep_list_projects link ON link.prep_list_id = prep.id
LEFT JOIN workspaces.groups grp ON grp.id = link.group_id AND grp.archived_at IS NULL
WHERE $1::uuid[] IS NULL OR prep.id = ANY($1)
GROUP BY prep.id
ORDER BY lower(prep.name), prep.id
