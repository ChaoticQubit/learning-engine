use std::time::Duration;

use gateway_model::{Model, ModelError};
use model_http::{Holding, HttpModel, Provider};
use serde_json::{Value, json};

use crate::server::{Answer, Server};
use crate::wire::{model_name, reply};
use crate::{good_json, prompt, settings};

const HOLDING: Holding = Holding {
    context: 8192,
    stay: Duration::from_secs(600),
};

fn held(provider: Provider, url: &str) -> HttpModel {
    let model = HttpModel::new(settings(provider, url)).expect("good settings");
    model.holding(HOLDING)
}

fn bodies(server: &Server) -> Vec<Value> {
    let requests = server.requests();
    let body = |text: &str| serde_json::from_str(text).expect("a JSON body");
    requests.iter().map(|request| body(&request.body)).collect()
}

#[tokio::test]
async fn a_request_says_how_ollama_is_to_hold_the_model() {
    let server = Server::start(reply(Provider::Ollama, &good_json()));
    let asked = held(Provider::Ollama, &server.url)
        .complete(&prompt())
        .await;
    assert!(asked.is_ok());
    let body = &bodies(&server)[0];
    assert_eq!(body["keep_alive"], json!(600));
    assert_eq!(
        body["options"],
        json!({"num_predict": 321, "num_ctx": 8192})
    );
}

#[tokio::test]
async fn loading_sends_no_words_and_the_same_room() {
    let server = Server::start(Answer::json(200, &json!({"done_reason": "load"})));
    let loaded = held(Provider::Ollama, &server.url).load().await;
    assert_eq!(loaded, Ok(()));
    assert_eq!(server.requests()[0].path, "/api/chat");
    let asked = json!({
        "model": model_name(Provider::Ollama),
        "messages": [],
        "stream": false,
        "keep_alive": 600,
        "options": {"num_ctx": 8192},
    });
    assert_eq!(bodies(&server), [asked]);
}

#[tokio::test]
async fn loading_where_nobody_listens_is_unreachable() {
    let loaded = held(Provider::Ollama, crate::NOBODY).load().await;
    assert_eq!(loaded, Err(ModelError::Unreachable));
}

#[tokio::test]
async fn a_model_elsewhere_is_neither_loaded_nor_told_how_to_be_held() {
    for provider in [
        Provider::Anthropic,
        Provider::OpenAi,
        Provider::OpenAiCompatible,
    ] {
        let server = Server::start(reply(provider, &good_json()));
        let model = held(provider, &server.url);
        assert_eq!(model.load().await, Ok(()));
        assert!(server.requests().is_empty());
        assert!(model.complete(&prompt()).await.is_ok());
        let body = &server.requests()[0].body;
        assert!(!body.contains("num_ctx") && !body.contains("keep_alive"));
    }
}
