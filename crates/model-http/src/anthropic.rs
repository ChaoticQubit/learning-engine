use gateway_model::{ModelError, Prompt, Usage};
use serde_json::{Value, json};

use crate::reply::Said;
use crate::schema::schema;

pub(crate) fn request(prompt: &Prompt, model: &str) -> Value {
    json!({
        "model": model,
        "stream": false,
        "system": prompt.rules(),
        "messages": [{"role": "user", "content": prompt.input()}],
        "output_config": {
            "format": {"type": "json_schema", "schema": schema(prompt.shape())},
        },
        "max_tokens": prompt.most_tokens(),
    })
}

pub(crate) fn said(body: &Value) -> Result<Said<'_>, ModelError> {
    let blocks = body["content"].as_array();
    let blocks = blocks.ok_or(ModelError::Rejected { status: None })?;
    Ok(Said {
        empty: blocks.iter().all(is_unsigned_thought),
        text: joined(blocks)?,
        ending: body["stop_reason"].as_str(),
        refused: false,
        model: body["model"].as_str(),
        usage: usage(&body["usage"]),
    })
}

fn is_unsigned_thought(block: &Value) -> bool {
    let signed = block["signature"].as_str().is_some_and(|s| !s.is_empty());
    block["type"] == "thinking" && !signed
}

/// The text blocks with an empty line between them.
fn joined(blocks: &[Value]) -> Result<Option<String>, ModelError> {
    let broken = ModelError::Rejected { status: None };
    let mut all: Option<String> = None;
    for block in blocks {
        if block["type"].as_str().ok_or(broken)? != "text" {
            continue;
        }
        let text = block["text"].as_str().ok_or(broken)?;
        match &mut all {
            Some(all) if !all.is_empty() => {
                let gap = if all.ends_with('\n') { "\n" } else { "\n\n" };
                all.push_str(gap);
                all.push_str(text);
            }
            _ => all = Some(text.to_string()),
        }
    }
    Ok(all)
}

/// The input holds what was written to and read from the cache.
fn usage(usage: &Value) -> Usage {
    if !usage.is_object() {
        return Usage::default();
    }
    let tokens = |name: &str| usage[name].as_u64().unwrap_or(0);
    let input = tokens("input_tokens")
        .saturating_add(tokens("cache_creation_input_tokens"))
        .saturating_add(tokens("cache_read_input_tokens"));
    Usage {
        input: u32::try_from(input).ok(),
        output: u32::try_from(tokens("output_tokens")).ok(),
    }
}
