-- Whether a team on the list holds the user.
SELECT EXISTS (
    SELECT 1
    FROM workspaces.group_teams link
    JOIN workspaces.team_members member ON member.team_id = link.team_id
    WHERE link.group_id = $1 AND member.user_id = $2
) AS "via_team!"
