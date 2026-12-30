mod failures;
mod holding;
mod limits;
mod ready;
mod requests;
mod server;
mod wire;

use std::process::Command;
use std::time::Duration;

use gateway_model::{Completion, Field, Fields, Items, Model, ModelError, Prompt, Shape, Words};
use model_http::{HttpModel, Key, Provider, Settings, SettingsError};
use serde_json::{Value, json};

use crate::server::{Answer, Server};
use crate::wire::{PROVIDERS, endpoint, model_name, reply};

const KEY: &str = "made-up-key-zebra";
const RULES: &str = "rules-marker-otter";
const INPUT: &str = "input-marker-heron";
const REPLY: &str = "reply-marker-lynx";

fn settings(provider: Provider, url: &str) -> Settings {
    Settings {
        provider,
        endpoint: endpoint(provider, url),
        model: model_name(provider).to_string(),
        key: Some(Key::new(KEY.to_string())),
        longest_wait: Duration::from_secs(20),
    }
}

fn prompt() -> Prompt {
    let field = |name: &str, shape: Shape| Field {
        name: name.to_string(),
        note: format!("the {name}"),
        shape,
    };
    let words = Words::new(vec!["easy".to_string(), "hard".to_string()]).expect("a good shape");
    let question = Fields::new(vec![
        field("text", Shape::Text),
        field("page", Shape::Whole),
        field("level", Shape::OneOf(words)),
    ]);
    let list = Items::new(Shape::Object(question.expect("a good shape"))).expect("a good shape");
    let top = Fields::new(vec![field("questions", Shape::List(list))]).expect("a good shape");
    Prompt::new(
        RULES.to_string(),
        INPUT.to_string(),
        Shape::Object(top),
        321,
    )
    .expect("a good shape")
}

fn good_json() -> String {
    json!({"questions": [{"text": REPLY, "page": 3, "level": "easy"}]}).to_string()
}

async fn ask(settings: Settings) -> Result<Completion, ModelError> {
    HttpModel::new(settings)
        .expect("good settings")
        .complete(&prompt())
        .await
}

#[tokio::test]
async fn every_provider_gets_its_own_path_headers_and_body() {
    for wire in PROVIDERS {
        let server = Server::start(reply(wire.provider, &good_json()));
        let done = ask(settings(wire.provider, &server.url)).await.unwrap();
        assert_eq!(done.json, good_json());
        assert_eq!(done.model, "answering-model");
        assert_eq!((done.usage.input, done.usage.output), (Some(11), Some(7)));

        let requests = server.requests();
        assert_eq!(requests.len(), 1);
        assert_eq!(requests[0].path, wire.path);
        for (name, value) in wire.headers {
            assert!(requests[0].header(name) == Some(*value), "{name}");
        }
        for name in ["authorization", "x-api-key"] {
            let wanted = wire.headers.iter().any(|(header, _)| *header == name);
            assert_eq!(requests[0].header(name).is_some(), wanted, "{name}");
        }
        let body: Value = serde_json::from_str(&requests[0].body).unwrap();
        wire.check_body(&body);
    }
}

#[tokio::test]
async fn a_compatible_server_may_go_without_a_key() {
    let server = Server::start(reply(Provider::OpenAiCompatible, &good_json()));
    let mut without = settings(Provider::OpenAiCompatible, &server.url);
    without.key = None;
    ask(without).await.unwrap();

    let requests = server.requests();
    assert_eq!(requests[0].path, "/v1/chat/completions");
    assert!(requests[0].header("authorization").is_none());
}

#[test]
fn only_https_or_this_machine_is_accepted() {
    let with = |endpoint: &str| {
        let mut settings = settings(Provider::OpenAi, "");
        settings.endpoint = endpoint.to_string();
        HttpModel::new(settings).err()
    };
    for good in [
        "https://api.example.com/v1/",
        "http://127.0.0.1:8080/v1",
        "http://127.8.9.10/",
        "http://[::1]:11434/",
        "http://LOCALHOST:11434/",
    ] {
        assert_eq!(with(good), None, "{good}");
    }
    for open in [
        "http://api.example.com/v1/",
        "http://192.168.1.20:11434/",
        "http://0.0.0.0:11434/",
        "http://127.0.0.1.example.com/",
        "http://localhost.example.com/",
    ] {
        assert_eq!(with(open), Some(SettingsError::OpenEndpoint), "{open}");
    }
    for bad in [
        "",
        "api.example.com",
        "ftp://127.0.0.1/",
        "http://localhost@example.com/",
        "https://name:word@example.com/",
        "https://example.com/v1/?key=1",
        "https://example.com/v1/#part",
    ] {
        assert_eq!(with(bad), Some(SettingsError::BadEndpoint), "{bad}");
    }
}

#[test]
fn a_paid_provider_needs_a_key() {
    for provider in [Provider::Anthropic, Provider::OpenAi] {
        for key in [None, Some(Key::new(" \n".to_string()))] {
            let mut without = settings(provider, "https://example.com");
            without.key = key;
            assert_eq!(HttpModel::new(without).err(), Some(SettingsError::NoKey));
        }
    }
}

#[tokio::test]
async fn a_model_name_is_sent_as_it_is() {
    for (provider, name) in [
        (Provider::Anthropic, "some-model-max"),
        (Provider::Anthropic, "other::some-model"),
        (Provider::OpenAi, "other::some-model"),
        (Provider::Ollama, "other::some-model"),
    ] {
        let server = Server::start(reply(provider, &good_json()));
        let mut asked = settings(provider, &server.url);
        asked.model = name.to_string();
        ask(asked).await.unwrap();
        let body: Value = serde_json::from_str(&server.requests()[0].body).unwrap();
        assert_eq!(body["model"], json!(name));
    }
}

#[tokio::test]
async fn a_redirect_takes_nothing_to_another_server() {
    for wire in PROVIDERS {
        let other = Server::start(reply(wire.provider, &good_json()));
        let first = Server::start(Answer::Reply {
            status: 307,
            headers: vec![("location", format!("{}{}", other.url, wire.path))],
            body: "{}".to_string(),
        });
        let failed = ask(settings(wire.provider, &first.url)).await.unwrap_err();
        assert_eq!(failed, ModelError::Rejected { status: Some(307) });
        assert_eq!(first.requests().len(), 1);
        assert_eq!(other.requests().len(), 0);
    }
}

#[tokio::test]
async fn no_text_of_the_request_or_reply_is_printed() {
    let echo = json!({"error": {"message": format!("{KEY} {INPUT} {REPLY}")}});
    for wire in PROVIDERS {
        let asked = settings(wire.provider, "https://example.com");
        let mut printed = format!("{asked:?} {:?}", prompt());

        let good = Server::start(reply(wire.provider, &good_json()));
        let done = ask(settings(wire.provider, &good.url)).await.unwrap();
        printed += &format!("{done:?}");
        let bad = Server::start(Answer::json(400, &echo));
        let failed = ask(settings(wire.provider, &bad.url)).await.unwrap_err();
        printed += &format!("{failed} {failed:?}");

        for marker in [KEY, RULES, INPUT, REPLY] {
            assert!(!printed.contains(marker), "{marker}");
        }
    }
}

#[tokio::test]
async fn the_model_name_a_server_sends_is_not_printed() {
    let body = json!({
        "model": "name-marker-newt",
        "message": {"role": "assistant", "content": good_json()},
        "done": true, "done_reason": "stop",
    });
    let server = Server::start(Answer::json(200, &body));
    let done = ask(settings(Provider::Ollama, &server.url)).await.unwrap();
    assert_eq!(done.model, "name-marker-newt");
    assert!(!format!("{done:?}").contains("name-marker-newt"));
}

#[tokio::test]
async fn white_space_around_a_key_is_not_sent() {
    let server = Server::start(reply(Provider::OpenAi, &good_json()));
    let mut spaced = settings(Provider::OpenAi, &server.url);
    spaced.key = Some(Key::new(format!(" \t{KEY}\r\n")));
    ask(spaced).await.unwrap();
    let wanted = format!("Bearer {KEY}");
    assert!(server.requests()[0].header("authorization") == Some(wanted.as_str()));
}

#[tokio::test]
async fn a_server_that_never_answers_is_unreachable() {
    let server = Server::start(Answer::Silence);
    let mut short = settings(Provider::Ollama, &server.url);
    short.longest_wait = Duration::from_millis(200);
    assert_eq!(ask(short).await.unwrap_err(), ModelError::Unreachable);
    assert_eq!(server.requests().len(), 1);
}

/// A port the system hands out to nobody. One that was free a moment ago may
/// belong to the server of another test.
const NOBODY: &str = "http://127.0.0.1:1";

#[tokio::test]
async fn a_port_nobody_listens_on_is_unreachable() {
    let failed = ask(settings(Provider::Ollama, NOBODY)).await.unwrap_err();
    assert_eq!(failed, ModelError::Unreachable);
}

const CHILD: &str = "MODEL_HTTP_CHILD";

/// Runs the next test in a test process of its own, where the environment holds
/// keys and a proxy.
#[test]
fn keys_and_proxies_of_the_environment_are_left_alone() {
    let trap = Server::start(Answer::json(200, &json!({})));
    let mut child = Command::new(std::env::current_exe().unwrap());
    child.args([
        "--exact",
        "asks_beside_keys_and_a_proxy",
        "--include-ignored",
    ]);
    for name in ["ANTHROPIC_API_KEY", "OPENAI_API_KEY", "OLLAMA_API_KEY"] {
        child.env(name, "environment-key-badger");
    }
    for name in ["HTTP_PROXY", "http_proxy", "ALL_PROXY", "all_proxy"] {
        child.env(name, &trap.url);
    }
    child.env_remove("NO_PROXY").env_remove("no_proxy");
    let ran = child.env(CHILD, "1").output().unwrap();

    let said = String::from_utf8_lossy(&ran.stdout);
    assert!(ran.status.success(), "{said}");
    assert!(said.contains("1 passed"), "{said}");
    assert_eq!(trap.requests().len(), 0);
}

#[tokio::test]
#[ignore = "only in the process that the test above starts"]
async fn asks_beside_keys_and_a_proxy() {
    assert!(std::env::var_os(CHILD).is_some(), "not started by its test");
    for wire in PROVIDERS {
        let server = Server::start(reply(wire.provider, &good_json()));
        ask(settings(wire.provider, &server.url)).await.unwrap();
        let mut without = settings(wire.provider, &server.url);
        without.key = None;
        if let Ok(model) = HttpModel::new(without) {
            model.complete(&prompt()).await.unwrap();
        }
        for request in server.requests() {
            assert!(!request.holds("environment-key-badger"));
        }
        assert!(!server.requests().is_empty());
    }
}

const PASSAGE: &str = "Water boils at 100 degrees Celsius at sea level. Higher up the air \
    pressure is lower, so water boils at a lower temperature.";

#[tokio::test]
#[ignore = "asks the Ollama on this machine for one question"]
async fn a_local_ollama_drafts_a_question() {
    let field = |name: &str| Field {
        name: name.to_string(),
        note: format!("the {name}"),
        shape: Shape::Text,
    };
    let shape = Fields::new(vec![field("question"), field("answer")]).unwrap();
    let rules = "Write one quiz question about the text, with its answer.";
    let asked = Prompt::new(
        rules.to_string(),
        PASSAGE.to_string(),
        Shape::Object(shape),
        8000,
    );
    let model = HttpModel::new(Settings {
        provider: Provider::Ollama,
        endpoint: "http://127.0.0.1:11434/".to_string(),
        model: "qwen3.6:35b-a3b".to_string(),
        key: None,
        longest_wait: Duration::from_secs(600),
    });
    let done = model.unwrap().complete(&asked.unwrap()).await.unwrap();
    println!("{} {:?}\n{}", done.model, done.usage, done.json);
}
