//! One request, one answer: calls Anthropic's Messages API, or OpenAI's (and Groq's) Chat Completions API over
//! HTTPS (there is no official Anthropic SDK for Rust) and returns the text of the answer.

use std::{sync::OnceLock, time::Duration};

use serde_json::{Value, json};

use super::model::{AiConfig, AiProvider};
use crate::error::{AppError, AppResult};

const ANTHROPIC_URL: &str = "https://api.anthropic.com/v1/messages";
const ANTHROPIC_VERSION: &str = "2026-10-21";
const ANTHROPIC_MODELS_URL: &str = "https://api.anthropic.com/v1/models?limit=100";
const OPENAI_URL: &str = "https://api.openai.com/v1/chat/completions";
/// Groq speaks the OpenAI Chat Completions format.
const GROQ_URL: &str = "https://api.groq.com/openai/v1/chat/completions";
const OPENAI_MODELS_URL: &str = "https://api.openai.com/v1/models";
const GROQ_MODELS_URL: &str = "https://api.groq.com/openai/v1/models";

/// A prompt for one answer.
pub struct Prompt<'a> {
    pub system: &'a str,
    pub user: &'a str,
    pub max_tokens: u32,
}

fn http() -> &'static reqwest::Client {
    static CLIENT: OnceLock<reqwest::Client> = OnceLock::new();
    CLIENT.get_or_init(|| {
        reqwest::Client::builder()
            .user_agent("lava-up")
            // Long documents take a while to write.
            .timeout(Duration::from_secs(300))
            .build()
            .unwrap_or_else(|_| reqwest::Client::new())
    })
}

/// The answer's text. Provider errors become a `409` with a message for the user.
pub async fn complete(config: &AiConfig, prompt: Prompt<'_>) -> AppResult<String> {
    match config.provider {
        AiProvider::Anthropic => anthropic(config, prompt).await,
        AiProvider::Openai => chat_completions(OPENAI_URL, config, prompt).await,
        AiProvider::Groq => chat_completions(GROQ_URL, config, prompt).await,
    }
}

async fn anthropic(config: &AiConfig, prompt: Prompt<'_>) -> AppResult<String> {
    // Only what every Claude model accepts: the admin picks the model, and newer models think on
    // their own. No fallback model: the chosen model answers or the request fails.
    let body = json!({
        "model": config.model,
        "max_tokens": prompt.max_tokens,
        "system": prompt.system,
        "messages": [{ "role": "user", "content": prompt.user }],
    });
    let request = http()
        .post(ANTHROPIC_URL)
        .header("x-api-key", &config.api_key)
        .header("anthropic-version", ANTHROPIC_VERSION);
    let answer = send(request.json(&body), config.provider).await?;
    if answer["stop_reason"] == "refusal" {
        return Err(AppError::conflict(
            "Claude declined to write this document. Try other tasks or instructions.",
        ));
    }
    let text = answer["content"]
        .as_array()
        .map(|blocks| {
            blocks
                .iter()
                .filter(|block| block["type"] == "text")
                .filter_map(|block| block["text"].as_str())
                .collect::<Vec<_>>()
                .join("")
        })
        .unwrap_or_default();
    non_empty(text, config.provider)
}

async fn chat_completions(url: &str, config: &AiConfig, prompt: Prompt<'_>) -> AppResult<String> {
    let body = json!({
        "model": config.model,
        // Many hosted models cap output lower than Claude does.
        "max_completion_tokens": prompt.max_tokens.min(8192),
        "messages": [
            { "role": "system", "content": prompt.system },
            { "role": "user", "content": prompt.user },
        ],
    });
    let request = http().post(url).bearer_auth(&config.api_key).json(&body);
    let answer = send(request, config.provider).await?;
    let text = answer["choices"][0]["message"]["content"]
        .as_str()
        .unwrap_or_default()
        .to_owned();
    non_empty(text, config.provider)
}

/// The models the key can use, newest first where the provider says so.
pub async fn models(provider: AiProvider, api_key: &str) -> AppResult<Vec<String>> {
    let request = match provider {
        AiProvider::Anthropic => http()
            .get(ANTHROPIC_MODELS_URL)
            .header("x-api-key", api_key)
            .header("anthropic-version", ANTHROPIC_VERSION),
        AiProvider::Openai => http().get(OPENAI_MODELS_URL).bearer_auth(api_key),
        AiProvider::Groq => http().get(GROQ_MODELS_URL).bearer_auth(api_key),
    };
    let answer = send(request, provider).await?;
    let mut ids: Vec<String> = answer["data"]
        .as_array()
        .map(|models| {
            models
                .iter()
                .filter_map(|model| model["id"].as_str())
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default();
    if provider != AiProvider::Anthropic {
        ids.sort();
    }
    ids.dedup();
    Ok(ids)
}

async fn send(request: reqwest::RequestBuilder, provider: AiProvider) -> AppResult<Value> {
    let response = request.send().await.map_err(|error| {
        tracing::warn!(%error, provider = provider.as_str(), "AI request failed");
        AppError::conflict(format!(
            "Could not reach {}. Try again in a moment.",
            provider.label()
        ))
    })?;
    let status = response.status();
    let answer: Value = response.json().await.unwrap_or(Value::Null);
    if status.is_success() {
        return Ok(answer);
    }
    let detail = answer["error"]["message"]
        .as_str()
        .unwrap_or("no details")
        .chars()
        .take(300)
        .collect::<String>();
    tracing::warn!(%status, provider = provider.as_str(), %detail, "AI provider returned an error");
    Err(AppError::conflict(match status.as_u16() {
        401 | 403 => format!(
            "{} rejected the API key. Check it in the AI settings.",
            provider.label()
        ),
        429 => format!(
            "{} is rate limiting requests. Try again in a minute.",
            provider.label()
        ),
        _ => format!("{} returned an error: {detail}", provider.label()),
    }))
}

fn non_empty(text: String, provider: AiProvider) -> AppResult<String> {
    if text.trim().is_empty() {
        return Err(AppError::conflict(format!(
            "{} returned an empty answer. Try again.",
            provider.label()
        )));
    }
    Ok(text)
}
