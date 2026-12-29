use gateway_model::{Completion, ModelError, Shape, Usage};
use serde_json::Value;

use crate::shape_check::fits;

/// What a reply holds, whatever the provider's format.
pub(crate) struct Said<'a> {
    /// Neither a text nor a call. With no ending either, it is no reply.
    pub(crate) empty: bool,
    pub(crate) text: Option<String>,
    pub(crate) ending: Option<&'a str>,
    pub(crate) refused: bool,
    pub(crate) model: Option<&'a str>,
    pub(crate) usage: Usage,
}

/// Whether `message` holds neither a text nor a call.
pub(crate) fn is_empty(text: Option<&str>, message: &Value) -> bool {
    let calls = message["tool_calls"].as_array();
    text.is_none() && calls.is_none_or(Vec::is_empty)
}

pub(crate) fn count(tokens: &Value) -> Option<u32> {
    tokens
        .as_u64()
        .and_then(|tokens| u32::try_from(tokens).ok())
}

/// Only a reply the model finished, in the asked shape, is a good one. `asked`
/// names the model when the reply names none.
pub(crate) fn finished(
    said: Said<'_>,
    shape: &Shape,
    asked: &str,
) -> Result<Completion, ModelError> {
    if said.ending.is_none() && said.empty {
        return Err(ModelError::Rejected { status: None });
    }
    if said.refused {
        return Err(ModelError::Refused);
    }
    ended_well(said.ending)?;
    let json = said.text.ok_or(ModelError::BadReply)?;
    let value: Value = serde_json::from_str(&json).map_err(|_| ModelError::BadReply)?;
    if !fits(&value, shape) {
        return Err(ModelError::BadReply);
    }
    Ok(Completion {
        json,
        model: said.model.unwrap_or(asked).to_string(),
        usage: said.usage,
    })
}

/// The words for an ending, of every provider and of those that copy one.
fn ended_well(ending: Option<&str>) -> Result<(), ModelError> {
    match ending.unwrap_or_default() {
        "stop" | "end_turn" | "STOP" | "COMPLETE" | "completed" => Ok(()),
        "length"
        | "max_tokens"
        | "MAX_TOKENS"
        | "incomplete"
        | "max_output_tokens"
        | "model_context_window_exceeded"
        | "model_length" => Err(ModelError::CutOff),
        "content_filter"
        | "refusal"
        | "SAFETY"
        | "RECITATION"
        | "BLOCKLIST"
        | "PROHIBITED_CONTENT"
        | "SPII"
        | "IMAGE_SAFETY"
        | "IMAGE_PROHIBITED_CONTENT"
        | "IMAGE_RECITATION"
        | "LANGUAGE"
        | "ERROR_TOXIC" => Err(ModelError::Refused),
        _ => Err(ModelError::BadReply),
    }
}
