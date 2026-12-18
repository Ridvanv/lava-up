INSERT INTO workspaces.teams (name, color, description, created_by)
VALUES ($1, $2, $3, $4)
RETURNING id
