use gateway_model::{Model, ModelError};
use model_http::{HttpModel, Provider};
use serde_json::json;

use crate::server::{Answer, Server};
use crate::settings;
use crate::wire::model_name;

async fn ready(provider: Provider, url: &str) -> Result<(), ModelError> {
    let model = HttpModel::new(settings(provider, url)).expect("good settings");
    model.ready().await
}

#[tokio::test]
async fn ollama_is_asked_whether_it_holds_the_model() {
    let server = Server::start(Answer::json(200, &json!({"details": {}})));
    assert_eq!(ready(Provider::Ollama, &server.url).await, Ok(()));
    let requests = server.requests();
    assert_eq!(requests.len(), 1);
    assert_eq!(requests[0].path, "/api/show");
    let body = json!({"model": model_name(Provider::Ollama)});
    assert_eq!(requests[0].body, body.to_string());
}

#[tokio::test]
async fn a_model_ollama_does_not_hold_is_not_ready() {
    let server = Server::start(Answer::json(404, &json!({"error": "not found"})));
    let found = ready(Provider::Ollama, &server.url).await;
    assert_eq!(found, Err(ModelError::Rejected { status: Some(404) }));
}

#[tokio::test]
async fn nobody_listening_is_unreachable() {
    let found = ready(Provider::Ollama, "http://127.0.0.1:1").await;
    assert_eq!(found, Err(ModelError::Unreachable));
}

#[tokio::test]
async fn a_provider_with_no_such_question_is_taken_to_be_ready() {
    for provider in [Provider::Anthropic, Provider::OpenAi] {
        let server = Server::start(Answer::json(500, &json!({})));
        assert_eq!(ready(provider, &server.url).await, Ok(()));
        assert!(server.requests().is_empty());
    }
}
