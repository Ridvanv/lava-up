-- A new list starts with its space's workflow: every status the space's active lists use
-- (by name, ignoring case), in stage order. The first "not started" status is the default.
-- A space without lists yet still gets the original default workflow.
CREATE OR REPLACE FUNCTION workspaces.seed_group_statuses() RETURNS trigger AS $$
BEGIN
    WITH space_status AS (
        SELECT DISTINCT ON (lower(status.name))
               status.name, status.color, status.category, status.requires_note, status.position
        FROM workspaces.statuses status
        JOIN workspaces.groups work_group ON work_group.id = status.group_id
        WHERE work_group.workspace_id = NEW.workspace_id
          AND work_group.id <> NEW.id
          AND work_group.archived_at IS NULL
          AND status.archived_at IS NULL
        ORDER BY lower(status.name), status.position
    ),
    ranked AS (
        SELECT *, row_number() OVER (
                   ORDER BY CASE category
                                WHEN 'not_started' THEN 0 WHEN 'active' THEN 1
                                WHEN 'completed' THEN 2 ELSE 3 END,
                            position, name) AS rank
        FROM space_status
    ),
    limited AS (
        SELECT * FROM ranked WHERE rank <= 50
    ),
    default_rank AS (
        SELECT coalesce(min(rank) FILTER (WHERE category = 'not_started'), 1) AS rank FROM limited
    )
    INSERT INTO workspaces.statuses
        (group_id, name, color, category, position, is_default, requires_note, created_by)
    SELECT NEW.id, limited.name, limited.color, limited.category, limited.rank::integer,
           limited.rank = default_rank.rank, limited.requires_note, NEW.created_by
    FROM limited, default_rank;

    IF NOT FOUND THEN
        INSERT INTO workspaces.statuses (group_id, name, color, category, position, is_default, created_by)
        VALUES
            (NEW.id, 'To Do',       '#6b7280', 'not_started', 1, true,  NEW.created_by),
            (NEW.id, 'In Progress', '#3b82f6', 'active',      2, false, NEW.created_by),
            (NEW.id, 'In Review',   '#8b5cf6', 'active',      3, false, NEW.created_by),
            (NEW.id, 'Done',        '#22c55e', 'completed',   4, false, NEW.created_by);
    END IF;
    RETURN NULL;
END;
$$ LANGUAGE plpgsql;
