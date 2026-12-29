use std::time::Duration;

use async_trait::async_trait;
use gateway_model::{Completion, Model, ModelError, Prompt};
use reqwest::Url;
use reqwest::redirect::Policy;
use serde_json::Value;

use crate::reply::{Said, finished};
use crate::send::{Address, send};
use crate::settings::{Provider, Settings, SettingsError, checked_endpoint};
use crate::{anthropic, ollama, open_ai};

const LONGEST_CONNECT: Duration = Duration::from_secs(10);
const ANTHROPIC_VERSION: &str = "2023-06-01";

/// How one provider is spoken to.
struct Protocol {
    path: &'static str,
    request: fn(&Prompt, &str) -> Value,
    said: fn(&Value) -> Result<Said<'_>, ModelError>,
}

const ANTHROPIC: Protocol = Protocol {
    path: "messages",
    request: anthropic::request,
    said: anthropic::said,
};
const OPEN_AI: Protocol = Protocol {
    path: "chat/completions",
    request: open_ai::request,
    said: open_ai::said,
};
const OLLAMA: Protocol = Protocol {
    path: "api/chat",
    request: ollama::request,
    said: ollama::said,
};

/// A model reached over HTTP.
pub struct HttpModel {
    client: reqwest::Client,
    address: Address,
    protocol: Protocol,
    model: String,
}

impl HttpModel {
    pub fn new(settings: Settings) -> Result<Self, SettingsError> {
        let endpoint = checked_endpoint(&settings.endpoint)?;
        let protocol = match settings.provider {
            Provider::Anthropic => ANTHROPIC,
            Provider::OpenAi | Provider::OpenAiCompatible => OPEN_AI,
            Provider::Ollama => OLLAMA,
        };
        Ok(Self {
            client: http_client(&endpoint, settings.longest_wait)?,
            address: Address {
                url: endpoint
                    .join(protocol.path)
                    .map_err(|_| SettingsError::BadEndpoint)?,
                headers: headers(&settings)?,
            },
            protocol,
            model: settings.model,
        })
    }
}

#[async_trait]
impl Model for HttpModel {
    async fn complete(&self, prompt: &Prompt) -> Result<Completion, ModelError> {
        let request = (self.protocol.request)(prompt, &self.model);
        let most_tokens = prompt.most_tokens();
        let reply = send(&self.client, &self.address, &request, most_tokens).await?;
        let body = serde_json::from_slice(&reply);
        let body = body.map_err(|_| ModelError::Rejected { status: None })?;
        finished((self.protocol.said)(&body)?, prompt.shape(), &self.model)
    }
}

/// Only what is in the settings names the sender, never the environment. White
/// space around a key is no part of it.
fn headers(settings: &Settings) -> Result<Vec<(&'static str, String)>, SettingsError> {
    let key = settings.key.as_ref().map(|key| key.secret().trim());
    let key = key.filter(|key| !key.is_empty());
    let bearer = |key: &str| ("authorization", format!("Bearer {key}"));
    Ok(match (settings.provider, key) {
        (Provider::Ollama, _) | (Provider::OpenAiCompatible, None) => Vec::new(),
        (_, None) => return Err(SettingsError::NoKey),
        (Provider::Anthropic, Some(key)) => vec![
            ("x-api-key", key.to_string()),
            ("anthropic-version", ANTHROPIC_VERSION.to_string()),
        ],
        (Provider::OpenAi | Provider::OpenAiCompatible, Some(key)) => vec![bearer(key)],
    })
}

/// Redirects would take the key and the text to another server, and a proxy
/// would read what goes over `http` to this machine.
fn http_client(endpoint: &Url, longest_wait: Duration) -> Result<reqwest::Client, SettingsError> {
    let builder = reqwest::Client::builder()
        .redirect(Policy::none())
        .no_gzip()
        .no_brotli()
        .no_zstd()
        .no_deflate()
        .connect_timeout(LONGEST_CONNECT)
        .timeout(longest_wait);
    let builder = match endpoint.scheme() {
        "http" => builder.no_proxy(),
        _ => builder,
    };
    builder.build().map_err(|_| SettingsError::Client)
}
