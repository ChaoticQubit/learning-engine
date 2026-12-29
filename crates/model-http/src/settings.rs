use std::fmt;
use std::net::IpAddr;
use std::time::Duration;

use reqwest::Url;

use crate::key::Key;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Provider {
    Anthropic,
    OpenAi,
    OpenAiCompatible,
    /// Takes no key: one that is given is never sent.
    Ollama,
}

/// Where the model is and how to ask it.
#[derive(Clone, Debug)]
pub struct Settings {
    pub provider: Provider,
    /// The address the path of a request is added to. That of Ollama has no `v1/`.
    pub endpoint: String,
    pub model: String,
    pub key: Option<Key>,
    /// The longest a whole request may take.
    pub longest_wait: Duration,
}

/// Why settings were refused. No message repeats what was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SettingsError {
    BadEndpoint,
    /// `http` to another machine: the key and the text would travel in the open.
    OpenEndpoint,
    NoKey,
    /// A name the library would not send as it is.
    ModelName,
    Client,
}

impl fmt::Display for SettingsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::BadEndpoint => "the endpoint is not a plain https or http address",
            Self::OpenEndpoint => "only an address on this machine may use http",
            Self::NoKey => "this provider needs a key",
            Self::ModelName => "the model name cannot be sent as it is",
            Self::Client => "the HTTP client could not be set up",
        })
    }
}

impl std::error::Error for SettingsError {}

/// The endpoint, ending in `/`, so that a path can be added to it.
pub(crate) fn checked_endpoint(endpoint: &str) -> Result<Url, SettingsError> {
    let mut url = Url::parse(endpoint).map_err(|_| SettingsError::BadEndpoint)?;
    let named = !url.username().is_empty() || url.password().is_some();
    if named || url.query().is_some() || url.fragment().is_some() {
        return Err(SettingsError::BadEndpoint);
    }
    match url.scheme() {
        "https" => {}
        "http" if is_this_machine(&url) => {}
        "http" => return Err(SettingsError::OpenEndpoint),
        _ => return Err(SettingsError::BadEndpoint),
    }
    if !url.path().ends_with('/') {
        let path = format!("{}/", url.path());
        url.set_path(&path);
    }
    Ok(url)
}

fn is_this_machine(url: &Url) -> bool {
    let host = url.host_str().unwrap_or_default();
    let address = host.trim_start_matches('[').trim_end_matches(']');
    let loopback = |ip: IpAddr| ip.is_loopback();
    host == "localhost" || address.parse().is_ok_and(loopback)
}
