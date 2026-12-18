-- Tasks of one list for a delivery document: in the chosen sprints and/or the backlog, in the
-- chosen statuses (by default: done, or a status that asks for a work note, like "Acceptance"),
-- with their work notes and logged time.
SELECT work_group.key || '-' || task.number AS "key!",
       task.title,
       left(task.description, 1500) AS description,
       task.parent_task_id IS NOT NULL AS "is_subtask!",
       status.name AS status_name,
       status.category::text AS "status_category!",
       task.story_points,
       sprint.name AS "sprint_name?",
       COALESCE((
           SELECT string_agg(account.display_name, ', ' ORDER BY account.display_name)
           FROM tasks.task_assignees assignee
           JOIN auth.users account ON account.id = assignee.user_id
           WHERE assignee.task_id = task.id
       ), '') AS "assignees!",
       COALESCE((
           SELECT (sum(extract(epoch FROM entry.ended_at - entry.started_at)) / 60)::bigint
           FROM tasks.time_entries entry
           WHERE entry.task_id = task.id AND entry.ended_at IS NOT NULL
       ), 0) AS "logged_minutes!",
       COALESCE((
           SELECT jsonb_agg(jsonb_build_object(
                      'status', note.status_name,
                      'author', COALESCE(author.display_name, 'Former member'),
                      'date', to_char(note.created_at, 'YYYY-MM-DD'),
                      'note', note.body) ORDER BY note.created_at)
           FROM tasks.work_notes note
           LEFT JOIN auth.users author ON author.id = note.author_id
           WHERE note.task_id = task.id
       ), '[]'::jsonb) AS "work_notes!"
FROM tasks.tasks task
JOIN workspaces.groups work_group ON work_group.id = task.group_id
JOIN workspaces.statuses status ON status.id = task.status_id
LEFT JOIN tasks.sprints sprint ON sprint.id = task.sprint_id
WHERE task.group_id = $1 AND task.archived_at IS NULL
  AND (task.sprint_id = ANY($2::uuid[]) OR ($3::boolean AND task.sprint_id IS NULL))
  AND CASE WHEN cardinality($4::uuid[]) = 0
           THEN status.category = 'completed' OR status.requires_note
           ELSE task.status_id = ANY($4::uuid[])
      END
ORDER BY sprint.start_date NULLS LAST, task.number
LIMIT 300
