use contract::{Code, ErrorBody};
use serde::de::DeserializeOwned;

use crate::error::BackendError;

/// Refuses every status but a 2xx.
pub fn check(status: u16, body: &[u8]) -> Result<(), BackendError> {
    if (200..300).contains(&status) {
        return Ok(());
    }
    let refusal = serde_json::from_slice(body);
    let unread = || unknown(format!("the program answered with status {status}"));
    Err(BackendError::Answered(refusal.unwrap_or_else(|_| unread())))
}

/// Reads the body of a successful answer.
pub fn parse<T: DeserializeOwned>(body: &[u8]) -> Result<T, BackendError> {
    serde_json::from_slice(body).map_err(|_| unreadable())
}

pub(crate) fn unreadable() -> BackendError {
    let message = "the answer of the program cannot be read".to_owned();
    BackendError::Answered(unknown(message))
}

fn unknown(message: String) -> ErrorBody {
    ErrorBody {
        code: Code::Unknown,
        message,
    }
}
