SELECT sprint.id, sprint.name, sprint.goal, sprint.start_date, sprint.end_date,
       sprint.status::text AS "status!"
FROM tasks.sprints sprint
WHERE sprint.group_id = $1 AND sprint.id = ANY($2::uuid[])
ORDER BY sprint.start_date, sprint.id
