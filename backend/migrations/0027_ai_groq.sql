-- Groq joins Anthropic and OpenAI as an AI provider.
ALTER TABLE integrations.ai_settings DROP CONSTRAINT ai_settings_provider_check;
ALTER TABLE integrations.ai_settings
    ADD CONSTRAINT ai_settings_provider_check CHECK (provider IN ('anthropic', 'openai', 'groq'));
