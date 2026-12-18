-- Changes the fields given (null keeps the stored value).
UPDATE workspaces.prep_lists
SET name = coalesce($2, name), steps = coalesce($3, steps)
WHERE id = $1
