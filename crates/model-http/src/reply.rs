use gateway_model::{Completion, ModelError, Usage};
use genai::chat::{ChatResponse, StopReason};
use serde_json::Value;

/// Only a reply the model finished, and that is JSON, is a good one. The name of
/// who answered is read from the reply: for Ollama the library repeats the asked one.
pub(crate) fn completion(response: ChatResponse) -> Result<Completion, ModelError> {
    let rejected = ModelError::Rejected { status: None };
    if !matches!(response.stop_reason, Some(StopReason::Completed(_))) {
        return Err(rejected);
    }
    let count = |tokens: Option<i32>| tokens.and_then(|tokens| u32::try_from(tokens).ok());
    let usage = Usage {
        input: count(response.usage.prompt_tokens),
        output: count(response.usage.completion_tokens),
    };
    let json = response.content.into_joined_texts().ok_or(rejected)?;
    serde_json::from_str::<Value>(&json).map_err(|_| rejected)?;
    let said = response.captured_raw_body.as_ref();
    let said = said.and_then(|body| body.get("model")?.as_str());
    let asked = || response.provider_model_iden.model_name.to_string();
    Ok(Completion {
        json,
        model: said.map_or_else(asked, str::to_string),
        usage,
    })
}

/// The library's errors hold the reply, so only their kind and status are read.
pub(crate) fn failure(error: genai::Error) -> ModelError {
    let (genai::Error::WebModelCall { webc_error, .. }
    | genai::Error::WebAdapterCall { webc_error, .. }) = error
    else {
        return ModelError::Rejected { status: None };
    };
    match webc_error {
        genai::webc::Error::ResponseFailedStatus { status, .. } => ModelError::Rejected {
            status: Some(status.as_u16()),
        },
        genai::webc::Error::Reqwest(cause) if !cause.is_builder() => ModelError::Unreachable,
        _ => ModelError::Rejected { status: None },
    }
}
