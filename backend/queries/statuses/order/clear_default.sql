UPDATE workspaces.statuses SET is_default = false WHERE group_id = $1 AND is_default
