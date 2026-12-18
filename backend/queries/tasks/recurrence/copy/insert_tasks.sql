WITH map AS (SELECT * FROM unnest($1::uuid[], $2::uuid[], $3::int[], $11::int[])
              AS m(old_id, new_id, number, level))
INSERT INTO tasks.tasks (id, group_id, workspace_id, number, parent_task_id, sprint_id, epic_id,
                   title, description, status_id, priority, story_points, start_date,
                   due_date, position, created_by, series_id, occurrence_no)
SELECT map.new_id, $4, $5, map.number,
       (SELECT parent_map.new_id FROM map parent_map WHERE parent_map.old_id = origin.parent_task_id),
       CASE WHEN origin.parent_task_id IS NULL AND sprint.status IN ('planned', 'active')
            THEN origin.sprint_id END,
       CASE WHEN epic.archived_at IS NULL THEN origin.epic_id END,
       origin.title, origin.description, $6, origin.priority, origin.story_points,
       origin.start_date + $7::int, origin.due_date + $7::int,
       CASE WHEN origin.parent_task_id IS NULL THEN $8::bigint ELSE origin.position END,
       origin.created_by,
       CASE WHEN origin.parent_task_id IS NULL THEN $9::uuid END,
       CASE WHEN origin.parent_task_id IS NULL THEN $10::int END
FROM map
JOIN tasks.tasks origin ON origin.id = map.old_id
LEFT JOIN tasks.sprints sprint ON sprint.id = origin.sprint_id
LEFT JOIN tasks.epics epic ON epic.id = origin.epic_id
WHERE map.level = $12
