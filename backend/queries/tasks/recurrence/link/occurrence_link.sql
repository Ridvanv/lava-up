SELECT series.id AS series_id, series.mode AS "mode: Mode", series.occurrences,
       series.schedule_version, series.latest_task_id, series.stopped_at,
       task.occurrence_no AS "occurrence_no!"
FROM tasks.tasks task
JOIN tasks.recurrence_series series ON series.id = task.series_id
WHERE task.id = $1 AND task.occurrence_no IS NOT NULL
