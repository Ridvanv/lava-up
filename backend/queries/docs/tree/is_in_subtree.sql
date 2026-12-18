SELECT EXISTS (SELECT 1 FROM docs.page_subtree($1) WHERE id = $2) AS "found!"
