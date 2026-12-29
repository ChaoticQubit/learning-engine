use std::time::Duration;

use async_trait::async_trait;
use gateway_model::{Completion, Model, ModelError, Prompt};
use genai::adapter::AdapterKind;
use genai::chat::{ChatMessage, ChatOptions, ChatRequest, JsonSpec, ReasoningEffort};
use genai::resolver::{AuthData, Endpoint};
use genai::{Client, Headers, ModelIden, ServiceTarget};
use reqwest::Url;
use reqwest::redirect::Policy;

use crate::failure::failure;
use crate::reply::completion;
use crate::schema::schema;
use crate::settings::{Provider, Settings, SettingsError, checked_endpoint};

const LONGEST_CONNECT: Duration = Duration::from_secs(10);

/// A model reached over HTTP.
pub struct HttpModel {
    client: Client,
    target: ServiceTarget,
}

impl HttpModel {
    pub fn new(settings: Settings) -> Result<Self, SettingsError> {
        let endpoint = checked_endpoint(&settings.endpoint)?;
        let http = http_client(&endpoint, settings.longest_wait)?;
        let client = Client::builder().with_reqwest(http).build();
        Ok(Self {
            client: client.map_err(|_| SettingsError::Client)?,
            target: target(&endpoint, settings)?,
        })
    }

    /// An effort in the options keeps the library from cutting an ending like
    /// `-max` off a model name. A budget of tokens is then not sent to OpenAI.
    fn options(&self, prompt: &Prompt) -> ChatOptions {
        let shape = JsonSpec::new("reply", schema(prompt.shape()));
        let options = ChatOptions::default()
            .with_max_tokens(prompt.most_tokens())
            .with_response_format(shape)
            .with_capture_raw_body(true);
        match self.target.model.adapter_kind {
            AdapterKind::OpenAI => options.with_reasoning_effort(ReasoningEffort::Budget(0)),
            _ => options,
        }
    }
}

#[async_trait]
impl Model for HttpModel {
    async fn complete(&self, prompt: &Prompt) -> Result<Completion, ModelError> {
        let request = ChatRequest::from_system(prompt.rules())
            .append_message(ChatMessage::user(prompt.input()));
        let options = self.options(prompt);
        let target = self.target.clone();
        let sent = self.client.exec_chat(target, request, Some(&options));
        completion(sent.await.map_err(failure)?, prompt.shape())
    }
}

/// Redirects would take the key and the text to another server, and a proxy
/// would read what goes over `http` to this machine.
fn http_client(endpoint: &Url, longest_wait: Duration) -> Result<reqwest::Client, SettingsError> {
    let builder = reqwest::Client::builder()
        .redirect(Policy::none())
        .connect_timeout(LONGEST_CONNECT)
        .timeout(longest_wait);
    let builder = match endpoint.scheme() {
        "http" => builder.no_proxy(),
        _ => builder,
    };
    builder.build().map_err(|_| SettingsError::Client)
}

/// Everything the library would otherwise look up, the environment included.
fn target(endpoint: &Url, settings: Settings) -> Result<ServiceTarget, SettingsError> {
    let kind = match settings.provider {
        Provider::Anthropic => AdapterKind::Anthropic,
        Provider::OpenAi | Provider::OpenAiCompatible => AdapterKind::OpenAI,
        Provider::Ollama => AdapterKind::Ollama,
    };
    if is_rewritten(kind, &settings.model) {
        return Err(SettingsError::ModelName);
    }
    let auth = match (settings.provider, settings.key) {
        (Provider::Ollama, _) => AuthData::None,
        (_, Some(key)) => AuthData::from_single(key.secret()),
        (Provider::OpenAiCompatible, None) => AuthData::RequestOverride {
            url: format!("{endpoint}chat/completions"),
            headers: Headers::default(),
        },
        (_, None) => return Err(SettingsError::NoKey),
    };
    Ok(ServiceTarget {
        endpoint: Endpoint::from_owned(endpoint.to_string()),
        auth,
        model: ModelIden::new(kind, settings.model),
    })
}

/// The library reads `name::` as a choice of provider and, for Anthropic, an
/// ending like `-max` as an effort. Both would change the name in silence.
fn is_rewritten(kind: AdapterKind, model: &str) -> bool {
    let shortened = || ReasoningEffort::from_model_name(model).0.is_some();
    model.contains("::") || kind == AdapterKind::Anthropic && shortened()
}
