SELECT revision.id, revision.version, revision.title, revision.author_id,
       author.display_name AS "author_name?", revision.created_at
FROM docs.doc_page_revisions revision
LEFT JOIN auth.users author ON author.id = revision.author_id
WHERE revision.page_id = $1 AND ($2::uuid IS NULL OR revision.id > $2)
ORDER BY revision.id
LIMIT $3
