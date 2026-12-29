use gateway_model::{ModelError, Prompt, Usage};
use serde_json::{Value, json};

use crate::reply::{Said, count, is_empty};
use crate::schema::schema;

pub(crate) fn request(prompt: &Prompt, model: &str) -> Value {
    json!({
        "model": model,
        "stream": false,
        "messages": [
            {"role": "system", "content": prompt.rules()},
            {"role": "user", "content": prompt.input()},
        ],
        "response_format": {
            "type": "json_schema",
            "json_schema": {"name": "reply", "strict": true, "schema": schema(prompt.shape())},
        },
        "max_tokens": prompt.most_tokens(),
    })
}

/// The content is one text or a list of parts, of which the texts count.
fn text(content: &Value) -> Option<String> {
    let part = |part: &Value| match part["type"].as_str() {
        Some("text") => part["text"].as_str().map(str::to_string),
        _ => None,
    };
    let text = match content {
        Value::String(text) => text.clone(),
        Value::Array(parts) => parts.iter().filter_map(part).collect(),
        _ => return None,
    };
    Some(text.trim().to_string()).filter(|text| !text.is_empty())
}

pub(crate) fn said(body: &Value) -> Result<Said<'_>, ModelError> {
    let choice = &body["choices"][0];
    let message = &choice["message"];
    let text = text(&message["content"]);
    Ok(Said {
        empty: is_empty(text.as_deref(), message),
        text,
        ending: choice["finish_reason"].as_str(),
        refused: message["refusal"].is_string(),
        model: body["model"].as_str(),
        usage: Usage {
            input: count(&body["usage"]["prompt_tokens"]),
            output: count(&body["usage"]["completion_tokens"]),
        },
    })
}
