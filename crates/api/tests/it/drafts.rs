use std::sync::Arc;

use api::router;
use async_trait::async_trait;
use axum::http::StatusCode;
use engine::{Completion, Model, ModelError, Prompt, Usage};
use serde_json::{Value, json};
use testkit::agreeing;

use crate::{Answer, App, ByHeader};

pub(crate) const LINE: &str = "Habit is the enormous fly-wheel of society";
pub(crate) const PASSAGE: &str =
    r#"{"page":0,"range":{"start":0,"end":42},"wanted":{"kinds":["typed"],"count":1}}"#;

/// A model that writes the same reply every time and agrees to every check.
struct Saying(String);

#[async_trait]
impl Model for Saying {
    async fn complete(&self, prompt: &Prompt) -> Result<Completion, ModelError> {
        let checked = agreeing(prompt, std::slice::from_ref(&self.0));
        Ok(Completion {
            json: checked.unwrap_or_else(|| self.0.clone()),
            model: "saying".into(),
            usage: Usage::default(),
        })
    }
}

pub(crate) fn reply(proof: &str) -> String {
    let question = json!({
        "proof": proof,
        "kind": "short",
        "question": "What is the fly-wheel of society?",
        "answer": "Habit",
        "wrong": [],
    });
    json!({"questions": [question]}).to_string()
}

fn app_saying(reply: String) -> App {
    App::on(|engine| router(engine.with_model(Arc::new(Saying(reply))), ByHeader))
}

async fn asked(app: &App, body: &str) -> (String, Answer) {
    let added = app.add_book("t", LINE).await;
    let book = added.book.id.uuid().to_string();
    let path = format!("/v1/books/{book}/drafts");
    let answer = app.post(&path, "application/json", body.to_owned()).await;
    (book, answer)
}

#[tokio::test]
async fn without_a_model_the_routes_say_so() {
    let app = App::new();
    assert_eq!(app.get("/v1/model").await.json(), json!({"ready": false}));
    let (_, answer) = asked(&app, PASSAGE).await;
    assert_eq!(answer.status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(answer.json()["code"], "no-model");
}

#[tokio::test]
async fn a_proposed_question_is_not_saved_until_it_is_sent_back() {
    let app = app_saying(reply("the enormous fly-wheel of society"));
    assert_eq!(app.get("/v1/model").await.json(), json!({"ready": true}));
    let (book, answer) = asked(&app, PASSAGE).await;
    assert_eq!(answer.status, StatusCode::OK);
    let proposed = answer.json()["questions"][0].clone();
    assert_eq!(proposed["book"], Value::String(book.clone()));
    assert_eq!(proposed["quotes"][0]["text"], LINE);
    let listed = format!("/v1/books/{book}/questions");
    assert_eq!(app.get(&listed).await.json()["cards"], json!([]));
    let kept = app.post("/v1/questions", "application/json", proposed.to_string());
    assert_eq!(kept.await.status, StatusCode::OK);
    let cards = app.get(&listed).await.json()["cards"].clone();
    assert_eq!(cards[0]["id"], proposed["id"]);
}

#[tokio::test]
async fn no_good_question_is_an_answer_and_not_an_error() {
    let app = app_saying(reply("habit is the engine of all science"));
    let (_, answer) = asked(&app, PASSAGE).await;
    assert_eq!(answer.status, StatusCode::OK);
    assert_eq!(answer.json(), json!({"questions": []}));
}

#[tokio::test]
async fn a_wrong_request_is_refused_before_the_model_is_asked() {
    let app = app_saying(reply("never read"));
    let too_many = PASSAGE.replace("\"count\":1", "\"count\":9");
    let (_, answer) = asked(&app, &too_many).await;
    assert_eq!(answer.status, StatusCode::BAD_REQUEST);
    let unknown = "/v1/books/00000000-0000-0000-0000-000000000009/drafts";
    let answer = app.post(unknown, "application/json", PASSAGE).await;
    assert_eq!(answer.status, StatusCode::NOT_FOUND);
    let answer = app.post(unknown, "text/plain", PASSAGE).await;
    assert_eq!(answer.status, StatusCode::UNSUPPORTED_MEDIA_TYPE);
}
