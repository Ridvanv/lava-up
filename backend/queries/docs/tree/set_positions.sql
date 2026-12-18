UPDATE docs.doc_pages page SET position = m.position
FROM unnest($1::uuid[], $2::int[]) AS m(id, position)
WHERE page.id = m.id
