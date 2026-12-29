use gateway_model::{Leeway, ModelError, Prompt, Usage};
use serde_json::{Value, json};

use crate::reply::{Said, count, is_empty};
use crate::schema::schema;

/// Low enough that a local model copies words as they stand, which it often
/// does not at its own default of 1.
const CLOSE_TEMPERATURE: f64 = 0.5;

pub(crate) fn request(prompt: &Prompt, model: &str) -> Value {
    let mut request = json!({
        "model": model,
        "stream": false,
        "options": {"num_predict": prompt.most_tokens()},
        "messages": [
            {"role": "system", "content": prompt.rules()},
            {"role": "user", "content": prompt.input()},
        ],
        "format": schema(prompt.shape()),
    });
    if prompt.is_quick() {
        request["think"] = json!(false);
    }
    match prompt.leeway() {
        Leeway::Usual => {}
        Leeway::Little => request["options"]["temperature"] = json!(CLOSE_TEMPERATURE),
        Leeway::None => request["options"]["temperature"] = json!(0),
    }
    request
}

pub(crate) fn said(body: &Value) -> Result<Said<'_>, ModelError> {
    let message = body.get("message");
    let message = message.ok_or(ModelError::Rejected { status: None })?;
    let text = message["content"].as_str().map(str::to_string);
    Ok(Said {
        empty: is_empty(text.as_deref(), message),
        text,
        ending: body["done_reason"].as_str(),
        refused: false,
        model: body["model"].as_str(),
        usage: Usage {
            input: count(&body["prompt_eval_count"]),
            output: count(&body["eval_count"]),
        },
    })
}
