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
       tasks.task_field_value_labels(task.id, $2) AS "fields!: Json<Vec<TaskFieldValue>>",
       task.created_by, task.created_at, task.updated_at, task.archived_at
FROM tasks.tasks task
JOIN workspaces.groups work_group ON work_group.id = task.group_id
JOIN workspaces.statuses status ON status.id = task.status_id
WHERE task.id = ANY($1)
