SELECT task.id, task.workspace_id, task.group_id,
       work_group.key || '-' || task.number AS "key!",
       task.number, task.parent_task_id, task.depth, task.sprint_id, task.epic_id, task.title,
       task.description, task.kind AS "kind: TaskKind",
       task.status_id,
       jsonb_build_object('id', status.id, 'name', status.name, 'color', status.color,
                          'category', status.category) AS "status!: Json<StatusLabel>",
       task.priority AS "priority: TaskPriority", task.story_points, task.start_date,
       task.due_date,
       task.position,
       (SELECT count(*) FROM tasks.tasks subtask WHERE subtask.parent_task_id = task.id
          AND subtask.archived_at IS NULL) AS "subtask_count!",
       tasks.subtask_points(task.id) AS "subtask_points!",
       (SELECT count(*) FILTER (WHERE item.done) FROM tasks.task_checklist_items item
        WHERE item.task_id = task.id) AS "checklist_done!",
       (SELECT count(*) FROM tasks.task_checklist_items item
        WHERE item.task_id = task.id) AS "checklist_total!",
       (SELECT count(*) FROM tasks.attachments file
        WHERE file.task_id = task.id) AS "attachment_count!",
       tasks.task_assignee_labels(task.id) AS "assignees!: Json<Vec<AssigneeLabel>>",
       tasks.task_tag_labels(task.id) AS "tags!: Json<Vec<TagLabel>>",
       tasks.task_field_value_labels(task.id, $31) AS "fields!: Json<Vec<TaskFieldValue>>",
       task.created_by, task.created_at, task.updated_at, task.archived_at
FROM tasks.tasks task
JOIN workspaces.groups work_group ON work_group.id = task.group_id
JOIN workspaces.workspaces workspace ON workspace.id = work_group.workspace_id
JOIN workspaces.statuses status ON status.id = task.status_id
CROSS JOIN LATERAL (SELECT CASE $1::text
    WHEN 'position' THEN task.position
    WHEN 'due_date' THEN coalesce((task.due_date - DATE '1970-01-01')::bigint,
                                  9223372036854775807)
    WHEN 'start_date' THEN coalesce((task.start_date - DATE '1970-01-01')::bigint,
                                    9223372036854775807)
    WHEN 'priority' THEN CASE task.priority WHEN 'urgent' THEN 1 WHEN 'high' THEN 2
                         WHEN 'normal' THEN 3 WHEN 'low' THEN 4 ELSE 5 END
    WHEN 'field' THEN coalesce((SELECT stored.sort_key FROM tasks.task_field_values stored
                                JOIN tasks.custom_fields sort_field ON sort_field.id = stored.field_id
                                WHERE stored.task_id = task.id
                                  AND stored.field_id = $21
                                  AND ($31 OR sort_field.visibility <> 'manager'::tasks.field_visibility)),
                               9223372036854775807)
    ELSE 0 END AS value) sort_key
WHERE (
    $2::uuid IS NULL
    OR task.group_id = $2
    OR EXISTS (SELECT 1 FROM tasks.task_group_links link WHERE link.task_id = task.id AND link.group_id = $2)
  )
  AND ($4 OR (
       workspace.archived_at IS NULL AND work_group.archived_at IS NULL
       AND EXISTS (SELECT 1 FROM workspaces.group_members member
                   WHERE member.group_id = task.group_id AND member.user_id = $3)
       AND ($2::uuid IS NULL OR task.group_id = $2 OR EXISTS (
           SELECT 1 FROM workspaces.group_members target WHERE target.group_id = $2 AND target.user_id = $3
       ))
  ))
  AND (task.archived_at IS NOT NULL) = $5
  AND ($6::uuid IS NULL OR task.status_id = $6)
  AND ($7::uuid IS NULL OR EXISTS (SELECT 1 FROM tasks.task_assignees assignee
       WHERE assignee.task_id = task.id AND assignee.user_id = $7))
  AND ($8::tasks.task_kind IS NULL OR task.kind = $8)
  AND ($9::tasks.task_priority IS NULL OR task.priority = $9)
  AND ($10::uuid IS NULL OR EXISTS (SELECT 1 FROM tasks.task_tags applied
       WHERE applied.task_id = task.id AND applied.tag_id = $10))
  AND ($11::date IS NULL OR task.start_date >= $11)
  AND ($12::date IS NULL OR task.start_date <= $12)
  AND ($13::date IS NULL OR task.due_date >= $13)
  AND ($14::date IS NULL OR task.due_date <= $14)
  AND ($15::uuid IS NULL OR task.parent_task_id = $15)
  AND (NOT $16 OR task.parent_task_id IS NULL)
  AND ($20::uuid IS NULL OR task.id IN (
       WITH RECURSIVE subtree AS (
           SELECT descendant.id FROM tasks.tasks descendant
           WHERE descendant.parent_task_id = $20
           UNION ALL
           SELECT child.id FROM tasks.tasks child
           JOIN subtree ON child.parent_task_id = subtree.id
       )
       SELECT id FROM subtree))
  AND ($22::uuid IS NULL
       OR EXISTS (SELECT 1 FROM tasks.task_field_values stored
                  JOIN tasks.custom_fields filter_field ON filter_field.id = stored.field_id
                  WHERE stored.task_id = task.id AND stored.field_id = $22
                    AND ($23::text IS NULL OR stored.match_key = $23)
                    AND $24::uuid IS NULL
                    AND ($31 OR filter_field.visibility <> 'manager'::tasks.field_visibility))
       OR EXISTS (SELECT 1 FROM tasks.task_field_labels chosen
                  JOIN tasks.custom_fields filter_field ON filter_field.id = chosen.field_id
                  WHERE chosen.task_id = task.id AND chosen.field_id = $22
                    AND ($24::uuid IS NULL OR chosen.option_id = $24)
                    AND $23::text IS NULL
                    AND ($31 OR filter_field.visibility <> 'manager'::tasks.field_visibility)))
  AND ($25::uuid IS NULL OR task.sprint_id = $25)
  AND (NOT $26 OR task.sprint_id IS NULL)
  AND ($27::uuid IS NULL OR task.epic_id = $27)
  AND ($28::text IS NULL OR strpos(lower(task.title), $28) > 0
       OR strpos(lower(work_group.key || '-' || task.number), $28) > 0)
  AND ($29::date IS NULL
       OR (coalesce(task.start_date, task.due_date) <= $30::date
           AND coalesce(task.due_date, task.start_date) >= $29))
  AND ($17::bigint IS NULL OR (sort_key.value, task.id) > ($17, $18::uuid))
ORDER BY sort_key.value, task.id
LIMIT $19
