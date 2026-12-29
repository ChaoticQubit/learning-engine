use std::time::SystemTime;

use gateway_model::ModelError;
use reqwest::header::{HeaderMap, RETRY_AFTER};
use serde_json::Value;

use crate::retry_after::wait;

/// The library's errors hold the reply, so their text is never passed on.
pub(crate) fn failure(error: genai::Error) -> ModelError {
    let (genai::Error::WebModelCall { webc_error, .. }
    | genai::Error::WebAdapterCall { webc_error, .. }) = error
    else {
        return ModelError::Rejected { status: None };
    };
    match webc_error {
        genai::webc::Error::ResponseFailedStatus {
            status,
            body,
            headers,
        } => refusal(status.as_u16(), &body, &headers),
        genai::webc::Error::Reqwest(cause) if !cause.is_builder() => ModelError::Unreachable,
        _ => ModelError::Rejected { status: None },
    }
}

fn refusal(status: u16, body: &str, headers: &HeaderMap) -> ModelError {
    if status == 402 || matches!(status, 400 | 403 | 429) && says_no_credit(body) {
        return ModelError::NoCredit;
    }
    match status {
        401 | 403 => ModelError::KeyRefused,
        429 | 503 | 529 => {
            let asked = headers.get(RETRY_AFTER);
            let asked = asked.and_then(|value| value.to_str().ok());
            let wait = asked.and_then(|value| wait(value, SystemTime::now()));
            ModelError::Busy { wait }
        }
        _ => ModelError::Rejected {
            status: Some(status),
        },
    }
}

/// Only the error itself is read: the rest of a reply may quote the book.
fn says_no_credit(body: &str) -> bool {
    let body: Value = serde_json::from_str(body).unwrap_or_default();
    let said = |part: &str| body["error"][part].as_str().unwrap_or_default();
    let kinds = ["insufficient_quota", "billing_error"];
    let message = said("message").to_ascii_lowercase();
    kinds.contains(&said("type"))
        || kinds.contains(&said("code"))
        || message.contains("credit balance is too low")
}
