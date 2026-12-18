UPDATE docs.doc_pages SET depth = depth + $2
WHERE id IN (SELECT id FROM docs.page_subtree($1) WHERE id <> $1)
