UPDATE integrations.github_webhook_deliveries SET processed_at = now(), error = $2 WHERE delivery_id = $1
