SELECT revision.id, revision.version, revision.title, revision.body, revision.author_id,
       author.display_name AS "author_name?", revision.created_at
FROM docs.doc_page_revisions revision
LEFT JOIN auth.users author ON author.id = revision.author_id
WHERE revision.page_id = $1 AND revision.version = $2
