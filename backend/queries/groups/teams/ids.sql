-- The teams on a list, by name.
SELECT team.id
FROM workspaces.group_teams link
JOIN workspaces.teams team ON team.id = link.team_id
WHERE link.group_id = $1
ORDER BY lower(team.name), team.id
