-- Makes the list the default of the projects in `$2`, taking them off any other list.
INSERT INTO workspaces.prep_list_projects (group_id, prep_list_id)
SELECT group_id, $1 FROM unnest($2::uuid[]) AS group_id
ON CONFLICT (group_id) DO UPDATE SET prep_list_id = EXCLUDED.prep_list_id
