SELECT id, event, signature_ok, received_at, processed_at, error
FROM integrations.github_webhook_deliveries
ORDER BY received_at DESC, id DESC
LIMIT $1
