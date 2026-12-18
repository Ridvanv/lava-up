SELECT watcher.user_id, account.display_name, watcher.added_at
FROM tasks.task_watchers watcher JOIN auth.users account ON account.id = watcher.user_id
WHERE watcher.task_id = $1
ORDER BY lower(account.display_name), watcher.user_id
