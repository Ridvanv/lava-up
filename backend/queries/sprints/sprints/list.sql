SELECT sprint.id, sprint.group_id, sprint.name, sprint.goal, sprint.start_date,
       sprint.end_date, sprint.status AS "status: SprintStatus",
       (SELECT jsonb_build_object('user_id', lead.id, 'display_name', lead.display_name)
        FROM auth.users lead WHERE lead.id = sprint.lead_id) AS "lead: Json<SprintLead>",
       sprint.created_by, sprint.started_at, sprint.completed_at,
       sprint.created_at, sprint.updated_at,
       tasks.plan_progress(sprint.id, NULL) AS "progress!: Json<Progress>",
       (SELECT to_jsonb(done) - 'sprint_id' - 'completed_by'
        FROM tasks.sprint_completions done WHERE done.sprint_id = sprint.id)
       AS "completion: Json<SprintCompletion>",
       (SELECT jsonb_build_object('locked_by', lock.locked_by,
                                  'locked_by_name', locker.display_name,
                                  'hidden_from', lock.hidden_from)
        FROM tasks.sprint_point_locks lock
        JOIN auth.users locker ON locker.id = lock.locked_by
        WHERE lock.sprint_id = sprint.id) AS "point_lock: Json<PointLock>"
FROM tasks.sprints sprint
WHERE sprint.group_id = $1
  AND ($2::tasks.sprint_status IS NULL OR sprint.status = $2)
  AND ($3::uuid IS NULL OR sprint.id > $3)
ORDER BY sprint.id
LIMIT $4
