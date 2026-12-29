use std::time::Duration;

use async_trait::async_trait;
use gateway_model::{Completion, Model, ModelError, Prompt};
use reqwest::Url;
use reqwest::redirect::Policy;
use serde_json::{Value, json};

use crate::holding::Holding;
use crate::reply::{Said, finished};
use crate::send::{Address, send};
use crate::settings::{Provider, Settings, SettingsError, checked_endpoint};
use crate::{anthropic, ollama, open_ai};

const LONGEST_CONNECT: Duration = Duration::from_secs(10);
const ANTHROPIC_VERSION: &str = "2023-06-01";
/// Room for what Ollama tells about a model, in the tokens `send` counts in.
const SHOWN_TOKENS: u32 = 4096;

/// How one provider is spoken to.
struct Protocol {
    path: &'static str,
    request: fn(&Prompt, &str) -> Value,
    said: fn(&Value) -> Result<Said<'_>, ModelError>,
    /// The path that tells whether a model is there, where there is one.
    shows: Option<&'static str>,
    /// Whether the model is loaded and kept as the requests ask.
    holds: bool,
}

const ANTHROPIC: Protocol = Protocol {
    path: "messages",
    request: anthropic::request,
    said: anthropic::said,
    shows: None,
    holds: false,
};
const OPEN_AI: Protocol = Protocol {
    path: "chat/completions",
    request: open_ai::request,
    said: open_ai::said,
    shows: None,
    holds: false,
};
const OLLAMA: Protocol = Protocol {
    path: "api/chat",
    request: ollama::request,
    said: ollama::said,
    shows: Some("api/show"),
    holds: true,
};

/// A model reached over HTTP.
pub struct HttpModel {
    client: reqwest::Client,
    address: Address,
    shown: Option<Address>,
    protocol: Protocol,
    model: String,
    holding: Option<Holding>,
}

impl HttpModel {
    pub fn new(settings: Settings) -> Result<Self, SettingsError> {
        let endpoint = checked_endpoint(&settings.endpoint)?;
        let protocol = match settings.provider {
            Provider::Anthropic => ANTHROPIC,
            Provider::OpenAi | Provider::OpenAiCompatible => OPEN_AI,
            Provider::Ollama => OLLAMA,
        };
        let address = |path: &str| {
            Ok(Address {
                url: endpoint
                    .join(path)
                    .map_err(|_| SettingsError::BadEndpoint)?,
                headers: headers(&settings)?,
            })
        };
        Ok(Self {
            client: http_client(&endpoint, settings.longest_wait)?,
            address: address(protocol.path)?,
            shown: protocol.shows.map(address).transpose()?,
            protocol,
            model: settings.model,
            holding: None,
        })
    }

    /// Asks for the model to be held so. Only Ollama can be asked: another
    /// provider is sent the same requests as without.
    pub fn holding(self, holding: Holding) -> Self {
        Self {
            holding: self.protocol.holds.then_some(holding),
            ..self
        }
    }

    fn hold(&self, request: &mut Value) {
        if let Some(holding) = self.holding {
            holding.ask(request);
        }
    }
}

#[async_trait]
impl Model for HttpModel {
    async fn complete(&self, prompt: &Prompt) -> Result<Completion, ModelError> {
        let mut request = (self.protocol.request)(prompt, &self.model);
        self.hold(&mut request);
        let most_tokens = prompt.most_tokens();
        let reply = send(&self.client, &self.address, &request, most_tokens).await?;
        let body = serde_json::from_slice(&reply);
        let body = body.map_err(|_| ModelError::Rejected { status: None })?;
        finished((self.protocol.said)(&body)?, prompt.shape(), &self.model)
    }

    async fn ready(&self) -> Result<(), ModelError> {
        let Some(address) = &self.shown else {
            return Ok(());
        };
        let asked = json!({"model": self.model});
        let shown = send(&self.client, address, &asked, SHOWN_TOKENS).await;
        shown.map(drop)
    }

    async fn load(&self) -> Result<(), ModelError> {
        if !self.protocol.holds {
            return Ok(());
        }
        let mut asked = json!({"model": self.model, "messages": [], "stream": false});
        self.hold(&mut asked);
        let loaded = send(&self.client, &self.address, &asked, SHOWN_TOKENS).await;
        loaded.map(drop)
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
