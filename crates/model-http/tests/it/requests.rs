use gateway_model::{Field, Fields, Items, Model, Prompt, Shape, Words};
use model_http::{HttpModel, Provider};

use crate::server::{Request, Server};
use crate::wire::{model_name, reply};
use crate::{KEY, settings};

const SCHEMA: &str = concat!(
    r#"{"type":"object","properties":{"#,
    r#""title":{"type":"string","description":"a \"note\""},"#,
    r#""page":{"type":"integer","description":"the page"},"#,
    r#""level":{"type":"string","enum":["easy","très \"hard\""],"description":"the level"},"#,
    r#""grid":{"type":"array","items":{"type":"array","items":{"type":"integer"}},"#,
    r#""description":"the grid"},"#,
    r#""rows":{"type":"array","items":{"type":"object","properties":{"#,
    r#""type":{"type":"string","description":"the type"},"#,
    r#""default":{"type":"array","items":{"type":"string"},"description":"the default"}},"#,
    r#""required":["type","default"],"additionalProperties":false},"description":"the rows"}},"#,
    r#""required":["title","page","level","grid","rows"],"additionalProperties":false}"#,
);
const MESSAGES: &str = concat!(
    r#"[{"role":"system","content":"Say \"é\"\nthen stop."},"#,
    r#"{"role":"user","content":"<a>\t\\ & 水"}]"#,
);
const JSON_TYPE: (&str, &str) = ("content-type", "application/json");
const ACCEPT: (&str, &str) = ("accept", "*/*");

fn field(name: &str, note: &str, shape: Shape) -> Field {
    Field {
        name: name.to_string(),
        note: note.to_string(),
        shape,
    }
}

fn list(shape: Shape) -> Shape {
    Shape::List(Items::new(shape).expect("a good shape"))
}

fn object(fields: Vec<Field>) -> Shape {
    Shape::Object(Fields::new(fields).expect("a good shape"))
}

/// Holds every kind of shape and text that has to be escaped.
fn prompt() -> Prompt {
    let words = vec!["easy".to_string(), "très \"hard\"".to_string()];
    let words = Words::new(words).expect("a good shape");
    let row = object(vec![
        field("type", "the type", Shape::Text),
        field("default", "the default", list(Shape::Text)),
    ]);
    let top = object(vec![
        field("title", "a \"note\"", Shape::Text),
        field("page", "the page", Shape::Whole),
        field("level", "the level", Shape::OneOf(words)),
        field("grid", "the grid", list(list(Shape::Whole))),
        field("rows", "the rows", list(row)),
    ]);
    let rules = "Say \"é\"\nthen stop.".to_string();
    Prompt::new(rules, "<a>\t\\ & 水".to_string(), top, 321).expect("a good prompt")
}

async fn sent(provider: Provider, keyed: bool) -> Request {
    sent_of(prompt(), provider, keyed).await
}

async fn sent_of(prompt: Prompt, provider: Provider, keyed: bool) -> Request {
    let server = Server::start(reply(provider, "{}"));
    let mut asked = settings(provider, &server.url);
    if !keyed {
        asked.key = None;
    }
    let model = HttpModel::new(asked).expect("good settings");
    let _wrong_shape = model.complete(&prompt).await;
    let mut requests = server.requests();
    assert_eq!(requests.len(), 1);
    requests.remove(0)
}

/// The host, the length and the accepted packing are left out.
fn check(request: &Request, path: &str, headers: &[(&str, &str)], body: &str) {
    assert_eq!(request.path, path);
    let own = ["host", "content-length", "accept-encoding"];
    let mut got: Vec<(&str, &str)> = request
        .headers
        .iter()
        .filter(|(name, _)| !own.contains(&name.as_str()))
        .map(|(name, value)| (name.as_str(), value.as_str()))
        .collect();
    got.sort_unstable();
    let mut wanted = headers.to_vec();
    wanted.sort_unstable();
    assert!(got == wanted, "{path}: the headers differ");
    assert_eq!(request.body, body);
}

#[tokio::test]
async fn the_request_to_anthropic_is_held() {
    let model = model_name(Provider::Anthropic);
    let body = format!(
        "{}{}{}{}{}",
        format_args!(r#"{{"model":"{model}","stream":false,"#),
        r#""system":"Say \"é\"\nthen stop.","#,
        r#""messages":[{"role":"user","content":"<a>\t\\ & 水"}],"#,
        format_args!(r#""output_config":{{"format":{{"type":"json_schema","schema":{SCHEMA}}}}},"#),
        r#""max_tokens":321}"#,
    );
    let headers = [
        ("anthropic-version", "2023-06-01"),
        ("x-api-key", KEY),
        JSON_TYPE,
        ACCEPT,
    ];
    let request = sent(Provider::Anthropic, true).await;
    check(&request, "/v1/messages", &headers, &body);
}

#[tokio::test]
async fn the_request_to_open_ai_and_its_likes_is_held() {
    let model = model_name(Provider::OpenAi);
    let body = format!(
        "{}{}{}",
        format_args!(r#"{{"model":"{model}","stream":false,"messages":{MESSAGES},"#),
        r#""response_format":{"type":"json_schema","json_schema":{"name":"reply","strict":true,"#,
        format_args!(r#""schema":{SCHEMA}}}}},"max_tokens":321}}"#),
    );
    let bearer = format!("Bearer {KEY}");
    let keyed = [("authorization", bearer.as_str()), JSON_TYPE, ACCEPT];
    let path = "/v1/chat/completions";
    for provider in [Provider::OpenAi, Provider::OpenAiCompatible] {
        check(&sent(provider, true).await, path, &keyed, &body);
    }
    let without = sent(Provider::OpenAiCompatible, false).await;
    check(&without, path, &[JSON_TYPE, ACCEPT], &body);
}

#[tokio::test]
async fn the_request_to_ollama_is_held() {
    let model = model_name(Provider::Ollama);
    let body = format!(
        "{}{}",
        format_args!(r#"{{"model":"{model}","stream":false,"options":{{"num_predict":321}},"#),
        format_args!(r#""messages":{MESSAGES},"format":{SCHEMA}}}"#),
    );
    for keyed in [true, false] {
        let request = sent(Provider::Ollama, keyed).await;
        check(&request, "/api/chat", &[JSON_TYPE, ACCEPT], &body);
    }
}

#[tokio::test]
async fn a_quick_prompt_turns_thinking_off_where_that_is_a_choice() {
    let quick = sent_of(prompt().quickly(), Provider::Ollama, false).await;
    let slow = sent(Provider::Ollama, false).await;
    let body = slow.body.strip_suffix('}').expect("an object");
    assert_eq!(quick.body, format!(r#"{body},"think":false}}"#));
    for provider in [Provider::Anthropic, Provider::OpenAi] {
        let quick = sent_of(prompt().quickly(), provider, true).await;
        assert_eq!(quick.body, sent(provider, true).await.body);
    }
}

#[tokio::test]
async fn little_leeway_lowers_the_temperature_of_a_local_model_only() {
    let cases = [
        (prompt().closely(), serde_json::json!(0.5)),
        (prompt().exactly(), serde_json::json!(0)),
    ];
    for (asked, temperature) in cases {
        let usual = sent(Provider::Ollama, false).await;
        let mut expected: serde_json::Value = serde_json::from_str(&usual.body).expect("JSON");
        expected["options"]["temperature"] = temperature;
        let local = sent_of(asked.clone(), Provider::Ollama, false).await;
        let local: serde_json::Value = serde_json::from_str(&local.body).expect("JSON");
        assert_eq!(local, expected);
        for provider in [Provider::Anthropic, Provider::OpenAi] {
            let paid = sent_of(asked.clone(), provider, true).await;
            assert_eq!(paid.body, sent(provider, true).await.body);
        }
    }
}
