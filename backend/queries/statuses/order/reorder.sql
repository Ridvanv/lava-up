WITH wanted AS (
    SELECT id, rank FROM unnest($2::uuid[]) WITH ORDINALITY AS requested (id, rank)
),
ranked AS (
    SELECT status.id,
           row_number() OVER (
               ORDER BY wanted.rank IS NULL, wanted.rank, status.position, status.id
           ) AS new_position
    FROM workspaces.statuses status
    LEFT JOIN wanted ON wanted.id = status.id
    WHERE status.group_id = $1
)
UPDATE workspaces.statuses
SET position = ranked.new_position::integer
FROM ranked
WHERE statuses.id = ranked.id AND statuses.position <> ranked.new_position
