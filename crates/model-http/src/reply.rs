use gateway_model::{Completion, ModelError, Shape, Usage};
use genai::chat::{ChatResponse, StopReason};
use serde_json::Value;

use crate::shape_check::fits;

/// Only a reply the model finished, in the asked shape, is a good one. The name
/// of who answered is read from the reply: for Ollama the library repeats the
/// asked one.
pub(crate) fn completion(response: ChatResponse, shape: &Shape) -> Result<Completion, ModelError> {
    let body = response.captured_raw_body.as_ref();
    if response.stop_reason.is_none() && response.content.is_empty() {
        return Err(ModelError::Rejected { status: None });
    }
    let refusal = body.and_then(|body| body.pointer("/choices/0/message/refusal"));
    if refusal.is_some_and(Value::is_string) {
        return Err(ModelError::Refused);
    }
    match response.stop_reason {
        Some(StopReason::Completed(_)) => {}
        Some(StopReason::ContentFilter(_)) => return Err(ModelError::Refused),
        Some(StopReason::MaxTokens(_)) => return Err(ModelError::CutOff),
        _ => return Err(ModelError::BadReply),
    }
    let said = body.and_then(|body| body.get("model")?.as_str());
    let asked = || response.provider_model_iden.model_name.to_string();
    let count = |tokens: Option<i32>| tokens.and_then(|tokens| u32::try_from(tokens).ok());
    let usage = Usage {
        input: count(response.usage.prompt_tokens),
        output: count(response.usage.completion_tokens),
    };
    let json = response.content.into_joined_texts();
    let json = json.ok_or(ModelError::BadReply)?;
    let value: Value = serde_json::from_str(&json).map_err(|_| ModelError::BadReply)?;
    if !fits(&value, shape) {
        return Err(ModelError::BadReply);
    }
    Ok(Completion {
        json,
        model: said.map_or_else(asked, str::to_string),
        usage,
    })
}
