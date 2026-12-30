use std::sync::Arc;
use std::time::Duration;

use api::router;
use axum::body::{Body, BodyDataStream};
use axum::http::{Request, StatusCode, header};
use contract::{Code, DraftLine};
use futures_util::StreamExt;
use serde_json::{Value, json};
use testkit::ScriptedModel;
use tokio::time::{Instant, timeout};
use tower::ServiceExt;

use crate::drafts::{LINE, PASSAGE, reply};
use crate::{App, ByHeader, sent};

pub(crate) const LINES: &str = "application/x-ndjson";

pub(crate) fn wish_for_two() -> String {
    PASSAGE.replace("\"count\":1", "\"count\":2")
}

/// A reply with one good question.
pub(crate) fn one() -> String {
    reply("the enormous fly-wheel of society")
}

/// A reply with two good questions.
fn two() -> String {
    let mut both: Value = serde_json::from_str(&one()).expect("JSON");
    let mut second = both["questions"][0].clone();
    second["question"] = json!("Which word names people living together?");
    second["answer"] = json!("Society");
    both["questions"] = json!([both["questions"][0], second]);
    both.to_string()
}

fn silent_after_one() -> ScriptedModel {
    ScriptedModel::silent_after([Ok(one())])
}

fn failing_after_one() -> ScriptedModel {
    ScriptedModel::saying([Ok(one()), Err(engine::ModelError::Unreachable)])
}

/// An app that asks `model`, and the path of the drafts of its one book.
async fn app(model: ScriptedModel) -> (App, String, Arc<ScriptedModel>) {
    let model = Arc::new(model.agreeing());
    let asked = model.clone();
    let app = App::on(|engine| router(engine.with_model(asked), ByHeader));
    let added = app.add_book("t", LINE).await;
    let path = format!("/v1/books/{}/drafts", added.book.id.uuid());
    (app, path, model)
}

/// An answer that is read while it is still written.
struct Coming {
    status: StatusCode,
    kind: String,
    body: BodyDataStream,
}

impl Coming {
    /// The next part of the body. It panics when nothing comes for an hour.
    async fn part(&mut self) -> Option<Vec<u8>> {
        let next = timeout(Duration::from_secs(3600), self.body.next()).await;
        let next = next.expect("something comes");
        next.map(|part| part.expect("a part of the body").to_vec())
    }

    /// The next part, which is one whole line.
    async fn line(&mut self) -> Option<DraftLine> {
        let part = self.part().await?;
        let ends = part.iter().filter(|byte| **byte == b'\n').count();
        assert_eq!((ends, part.last()), (1, Some(&b'\n')));
        Some(serde_json::from_slice(&part).expect("a line"))
    }

    async fn whole(mut self) -> Value {
        let part = self.part().await.expect("a body");
        serde_json::from_slice(&part).expect("a JSON body")
    }
}

/// A wish for two questions by a caller that accepts `accept`.
async fn asked(app: &App, path: &str, accept: Option<&str>) -> Coming {
    let mut request = Request::post(path).header(header::CONTENT_TYPE, "application/json");
    if let Some(accept) = accept {
        request = request.header(header::ACCEPT, accept);
    }
    let request = sent(request, Body::from(wish_for_two()));
    let response = app.router.clone().oneshot(request).await.expect("served");
    let (parts, body) = response.into_parts();
    let kind = parts.headers[header::CONTENT_TYPE].to_str();
    Coming {
        status: parts.status,
        kind: kind.expect("plain text").to_owned(),
        body: body.into_data_stream(),
    }
}

async fn asked_in_lines(app: &App, path: &str) -> Coming {
    asked(app, path, Some(LINES)).await
}

/// An app whose first wish has brought its first line, a question.
async fn after_one(model: ScriptedModel) -> (App, String, Arc<ScriptedModel>, Coming) {
    let (app, path, model) = app(model).await;
    let mut coming = asked_in_lines(&app, &path).await;
    is_question(coming.line().await);
    (app, path, model, coming)
}

fn is_question(line: Option<DraftLine>) {
    assert!(matches!(line, Some(DraftLine::Question(_))), "{line:?}");
}

fn error_of(line: Option<DraftLine>) -> Code {
    match line {
        Some(DraftLine::Error(why)) => why.code,
        other => panic!("an error, not {other:?}"),
    }
}

#[tokio::test(start_paused = true)]
async fn the_first_line_comes_while_the_model_still_writes_the_second() {
    let began = Instant::now();
    let (_app, _path, model, coming) = after_one(silent_after_one()).await;
    let still_writing = (began.elapsed(), model.writes().len(), model.open());
    assert_eq!(still_writing, (Duration::ZERO, 2, 1));
    assert_eq!(
        (coming.status, coming.kind.as_str()),
        (StatusCode::OK, LINES)
    );
}

#[tokio::test]
async fn each_question_is_a_line_and_the_end_says_how_many() {
    let cases = [(two(), 2), (r#"{"questions":[]}"#.to_owned(), 0)];
    for (written, count) in cases {
        let replies = std::iter::repeat_n(Ok(written), 3);
        let (app, path, _model) = app(ScriptedModel::saying(replies)).await;
        let mut coming = asked_in_lines(&app, &path).await;
        for _ in 0..count {
            is_question(coming.line().await);
        }
        assert_eq!(coming.line().await, Some(DraftLine::End { made: count }));
        assert_eq!(coming.line().await, None);
    }
}

#[tokio::test]
async fn a_failure_after_a_question_is_the_last_line() {
    let (_app, _path, _model, mut coming) = after_one(failing_after_one()).await;
    assert_eq!(error_of(coming.line().await), Code::NoModel);
    assert_eq!(coming.line().await, None);
}

#[tokio::test]
async fn a_caller_that_does_not_ask_for_lines_is_answered_as_before() {
    let refused = "application/json, application/x-ndjson; Q=0.0";
    for accept in [None, Some("*/*"), Some("application/json"), Some(refused)] {
        let (app, path, _model) = app(failing_after_one()).await;
        let coming = asked(&app, &path, accept).await;
        assert_eq!(coming.status, StatusCode::OK);
        assert_eq!(coming.kind, "application/json");
        let whole = coming.whole().await;
        assert_eq!(whole["questions"].as_array().map(Vec::len), Some(1));
    }
}

#[tokio::test]
async fn lines_can_be_one_of_the_kinds_a_caller_accepts() {
    let (app, path, _model) = app(failing_after_one()).await;
    let accept = "application/json, Application/X-NDJSON;q=0.9";
    let coming = asked(&app, &path, Some(accept)).await;
    assert_eq!(coming.kind, LINES);
}

#[tokio::test]
async fn a_failure_before_the_first_question_keeps_its_status() {
    let failing = ScriptedModel::saying([Err(engine::ModelError::Unreachable)]);
    let (app, path, _model) = app(failing).await;
    let coming = asked_in_lines(&app, &path).await;
    assert_eq!(coming.status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(coming.kind, "application/json");
    assert_eq!(coming.whole().await["code"], "no-model");
}

#[tokio::test(start_paused = true)]
async fn a_caller_that_leaves_the_lines_frees_the_turn_and_stops_the_model() {
    let (app, path, model, coming) = after_one(silent_after_one()).await;
    let second = asked_in_lines(&app, &path).await;
    assert_eq!(second.status, StatusCode::UNPROCESSABLE_ENTITY);
    drop(coming);
    assert_eq!(model.open(), 0);
    let third = asked_in_lines(&app, &path).await;
    assert_eq!(third.status, StatusCode::SERVICE_UNAVAILABLE);
}

#[tokio::test(start_paused = true)]
async fn the_lines_end_after_two_minutes() {
    let began = Instant::now();
    let (_app, _path, _model, mut coming) = after_one(silent_after_one()).await;
    assert_eq!(error_of(coming.line().await), Code::Unavailable);
    assert_eq!(began.elapsed().as_secs(), 120);
    assert_eq!(coming.line().await, None);
}
