-- Sprint points of a task's subtasks, rolled up the way ClickUp shows them on the parent:
-- the story points of every non-archived descendant (subtasks of subtasks too). An archived
-- subtask hides its own subtree. The parent's own estimate is not included.
CREATE FUNCTION tasks.subtask_points(parent uuid) RETURNS bigint
LANGUAGE sql STABLE AS $$
    WITH RECURSIVE descendant AS (
        SELECT child.id, child.story_points
        FROM tasks.tasks child
        WHERE child.parent_task_id = parent AND child.archived_at IS NULL
        UNION ALL
        SELECT child.id, child.story_points
        FROM tasks.tasks child
        JOIN descendant ON child.parent_task_id = descendant.id
        WHERE child.archived_at IS NULL
    )
    SELECT coalesce(sum(story_points), 0)::bigint FROM descendant
$$;
