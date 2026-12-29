use model_http::Provider;
use serde_json::{Value, json};

use crate::server::Answer;
use crate::{INPUT, RULES};

/// What one provider must receive.
pub(crate) struct Wire {
    pub(crate) provider: Provider,
    pub(crate) path: &'static str,
    pub(crate) headers: &'static [(&'static str, &'static str)],
    /// Where each part of the request sits in the body.
    system: &'static str,
    user: &'static str,
    schema: &'static str,
    most_tokens: &'static str,
}

const BEARER: &[(&str, &str)] = &[("authorization", "Bearer made-up-key-zebra")];

const OPEN_AI: Wire = Wire {
    provider: Provider::OpenAi,
    path: "/v1/chat/completions",
    headers: BEARER,
    system: "/messages/0/content",
    user: "/messages/1/content",
    schema: "/response_format/json_schema/schema",
    most_tokens: "/max_tokens",
};

pub(crate) const PROVIDERS: &[Wire] = &[
    Wire {
        provider: Provider::Anthropic,
        path: "/v1/messages",
        headers: &[
            ("x-api-key", "made-up-key-zebra"),
            ("anthropic-version", "2023-06-01"),
        ],
        system: "/system",
        user: "/messages/0/content",
        schema: "/output_config/format/schema",
        most_tokens: "/max_tokens",
    },
    OPEN_AI,
    Wire {
        provider: Provider::OpenAiCompatible,
        ..OPEN_AI
    },
    Wire {
        provider: Provider::Ollama,
        path: "/api/chat",
        headers: &[],
        system: "/messages/0/content",
        user: "/messages/1/content",
        schema: "/format",
        most_tokens: "/options/num_predict",
    },
];

impl Wire {
    pub(crate) fn check_body(&self, body: &Value) {
        let at = |place: &str| body.pointer(place).cloned().unwrap_or(Value::Null);
        assert_eq!(at("/model"), json!(model_name(self.provider)));
        assert!(at(self.system).to_string().contains(RULES), "{body}");
        assert!(!at(self.system).to_string().contains(INPUT), "{body}");
        assert!(at(self.user).to_string().contains(INPUT), "{body}");
        assert_eq!(at(self.schema), schema());
        assert_eq!(at(self.most_tokens), json!(321));
        for extra in [
            "/reasoning_effort",
            "/thinking",
            "/think",
            "/output_config/effort",
        ] {
            assert_eq!(at(extra), Value::Null, "{extra}");
        }
    }
}

fn schema() -> Value {
    let question = json!({
        "type": "object",
        "properties": {
            "text": {"type": "string", "description": "the text"},
            "page": {"type": "integer", "description": "the page"},
            "level": {"type": "string", "enum": ["easy", "hard"], "description": "the level"},
        },
        "required": ["text", "page", "level"],
        "additionalProperties": false,
    });
    json!({
        "type": "object",
        "properties": {
            "questions": {"type": "array", "items": question, "description": "the questions"},
        },
        "required": ["questions"],
        "additionalProperties": false,
    })
}

/// The ending of the longer name is one the library takes for an effort.
pub(crate) fn model_name(provider: Provider) -> &'static str {
    match provider {
        Provider::Anthropic => "some-model:q4",
        _ => "some-model:q4-max",
    }
}

pub(crate) fn endpoint(provider: Provider, url: &str) -> String {
    match provider {
        Provider::Ollama => format!("{url}/"),
        _ => format!("{url}/v1/"),
    }
}

/// A finished reply in the provider's own format.
pub(crate) fn reply(provider: Provider, text: &str) -> Answer {
    let body = match provider {
        Provider::Anthropic => json!({
            "id": "1", "type": "message", "role": "assistant", "model": "answering-model",
            "content": [{"type": "text", "text": text}],
            "stop_reason": "end_turn",
            "usage": {"input_tokens": 11, "output_tokens": 7},
        }),
        Provider::Ollama => json!({
            "model": "answering-model",
            "message": {"role": "assistant", "content": text},
            "done": true, "done_reason": "stop",
            "prompt_eval_count": 11, "eval_count": 7,
        }),
        _ => json!({
            "id": "1", "model": "answering-model",
            "choices": [{
                "index": 0,
                "message": {"role": "assistant", "content": text},
                "finish_reason": "stop",
            }],
            "usage": {"prompt_tokens": 11, "completion_tokens": 7, "total_tokens": 18},
        }),
    };
    Answer::json(200, &body)
}
