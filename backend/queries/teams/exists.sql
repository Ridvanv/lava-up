SELECT EXISTS (SELECT 1 FROM workspaces.teams WHERE id = $1) AS "exists!"
