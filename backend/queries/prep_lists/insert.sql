INSERT INTO workspaces.prep_lists (name, steps, created_by)
VALUES ($1, $2, $3)
RETURNING id
