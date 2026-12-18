INSERT INTO integrations.github_webhook_deliveries (id, delivery_id, event, signature_ok, payload)
VALUES ($1,$2,$3,$4,$5)
ON CONFLICT (delivery_id) DO NOTHING
