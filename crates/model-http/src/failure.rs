use std::time::SystemTime;

use gateway_model::ModelError;
use reqwest::header::{HeaderMap, RETRY_AFTER};
use serde_json::Value;

use crate::retry_after::wait;

/// A request that got no whole answer. One that could not be built never left.
pub(crate) fn lost(cause: reqwest::Error) -> ModelError {
    if cause.is_builder() {
        return ModelError::Rejected { status: None };
    }
    ModelError::Unreachable
}

pub(crate) fn refusal(status: u16, body: &[u8], headers: &HeaderMap) -> ModelError {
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
fn says_no_credit(body: &[u8]) -> bool {
    let body: Value = serde_json::from_slice(body).unwrap_or_default();
    let said = |part: &str| body["error"][part].as_str().unwrap_or_default();
    let kinds = ["insufficient_quota", "billing_error"];
    let message = said("message").to_ascii_lowercase();
    kinds.contains(&said("type"))
        || kinds.contains(&said("code"))
        || message.contains("credit balance is too low")
}
