-- Teams by name (all, or only `$1`), with how many active lists they are on.
SELECT team.id, team.name, team.color, team.description, team.created_at,
       (SELECT count(*)
        FROM workspaces.group_teams link
        JOIN workspaces.groups grp ON grp.id = link.group_id
        WHERE link.team_id = team.id AND grp.archived_at IS NULL)::bigint AS "list_count!"
FROM workspaces.teams team
WHERE $1::uuid[] IS NULL OR team.id = ANY($1)
ORDER BY lower(team.name), team.id
