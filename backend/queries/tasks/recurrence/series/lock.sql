SELECT id, workspace_id, group_id, latest_task_id,
       mode AS "mode: Mode", unit AS "unit: Unit",
       every, weekdays, month_day,
       ends_on, max_occurrences, copy_subtasks, occurrences, schedule_version, stopped_at
FROM tasks.recurrence_series WHERE id = $1 FOR UPDATE
