INSERT INTO docs.doc_page_block_snapshots (page_id, version, blocks, updated_at)
VALUES ($1, $2, $3, clock_timestamp())
ON CONFLICT (page_id) DO UPDATE SET version = EXCLUDED.version, blocks = EXCLUDED.blocks, updated_at = clock_timestamp()
