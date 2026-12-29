use gateway_model::ModelError;
use reqwest::header::{CONTENT_TYPE, HeaderMap};
use reqwest::{Client, RequestBuilder, Response, Url};
use serde_json::Value;

use crate::failure::{lost, refusal};

const LEAST_BYTES: usize = 64 * 1024;
const BYTES_PER_TOKEN: usize = 64;
const MOST_BYTES: usize = 2 * 1024 * 1024;
const MOST_ERROR_BYTES: usize = 64 * 1024;

/// The longest good reply read for a request of `most_tokens`: many times what
/// the tokens can fill, and never more than 2 MB.
fn longest_reply(most_tokens: u32) -> usize {
    let tokens = usize::try_from(most_tokens).unwrap_or(usize::MAX);
    let room = tokens.saturating_mul(BYTES_PER_TOKEN);
    room.saturating_add(LEAST_BYTES).min(MOST_BYTES)
}

/// Where a request goes and what names the sender.
pub(crate) struct Address {
    pub(crate) url: Url,
    pub(crate) headers: Vec<(&'static str, String)>,
}

impl Address {
    fn post(&self, client: &Client, body: &Value) -> RequestBuilder {
        let request = client.post(self.url.clone()).json(body);
        let named = self.headers.iter();
        named.fold(request, |request, (name, value)| {
            request.header(*name, value)
        })
    }
}

/// The bytes of a good reply. No body is read past its limit.
pub(crate) async fn send(
    client: &Client,
    address: &Address,
    body: &Value,
    most_tokens: u32,
) -> Result<Vec<u8>, ModelError> {
    let response = address.post(client, body).send().await.map_err(lost)?;
    let status = response.status();
    if !status.is_success() {
        let headers = response.headers().clone();
        let (said, _whole) = read(response, MOST_ERROR_BYTES).await?;
        return Err(refusal(status.as_u16(), &said, &headers));
    }
    if !is_json(response.headers()) {
        return Err(ModelError::Rejected { status: None });
    }
    let (reply, whole) = read(response, longest_reply(most_tokens)).await?;
    whole.then_some(reply).ok_or(ModelError::CutOff)
}

fn is_json(headers: &HeaderMap) -> bool {
    let kind = headers.get(CONTENT_TYPE);
    let kind = kind.and_then(|value| value.to_str().ok());
    kind.is_some_and(|kind| kind.starts_with("application/json"))
}

/// Reads at most `most` bytes, and says whether that was all of the body.
async fn read(mut response: Response, most: usize) -> Result<(Vec<u8>, bool), ModelError> {
    let mut body = Vec::new();
    while let Some(part) = response.chunk().await.map_err(lost)? {
        if part.len() > most - body.len() {
            return Ok((body, false));
        }
        body.extend_from_slice(&part);
    }
    Ok((body, true))
}
