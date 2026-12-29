use std::sync::Arc;
use std::time::Duration;

use contract::{BookId, Code};
use engine::{Engine, EngineError, ModelError, Writing};
use tempfile::TempDir;
use testkit::ScriptedModel;
use testkit::samples::scope;
use tokio::time::{Instant, sleep, timeout};

use crate::drafts::{asking, request};

const ONE: &str = r#"{"questions":[
{"proof":"the enormous fly-wheel of society","kind":"short",
"question":"What is the fly-wheel of society?","answer":"Habit","wrong":[]}]}"#;

/// An engine whose model writes [`ONE`] of the two questions that
/// [`request`] wishes for, and a book of learner 1.
async fn app(model: ScriptedModel) -> (TempDir, Engine, BookId, Arc<ScriptedModel>) {
    let model = Arc::new(model.agreeing());
    let (dir, engine, book) = asking(model.clone()).await;
    (dir, engine, book, model)
}

fn silent_after_one() -> ScriptedModel {
    ScriptedModel::silent_after([Ok(ONE.into())])
}

fn failing_after_one() -> ScriptedModel {
    ScriptedModel::saying([Ok(ONE.into()), Err(ModelError::Unreachable)])
}

async fn writing(engine: &Engine, book: BookId) -> Result<Writing, EngineError> {
    engine.drafts().write(&scope(1), book, request()).await
}

/// A wish whose first question has come.
async fn after_one(engine: &Engine, book: BookId) -> Writing {
    let mut writing = writing(engine, book).await.expect("started");
    assert_eq!(next(&mut writing).await, Some(Ok(())));
    writing
}

/// Whether the next is a question, or why there will be none. It panics when
/// nothing comes within an hour.
async fn next(writing: &mut Writing) -> Option<Result<(), Code>> {
    let next = timeout(Duration::from_secs(3600), writing.next()).await;
    let next = next.expect("something comes");
    next.map(|next| next.map(drop).map_err(|why| why.code))
}

#[tokio::test(start_paused = true)]
async fn a_question_comes_while_the_model_still_writes_the_next() {
    let (_dir, engine, book, model) = app(silent_after_one()).await;
    let began = Instant::now();
    let mut writing = writing(&engine, book).await.expect("started");
    assert_eq!(next(&mut writing).await, Some(Ok(())));
    assert_eq!(began.elapsed(), Duration::ZERO);
    assert_eq!((model.writes().len(), model.open()), (2, 1));
}

#[tokio::test(start_paused = true)]
async fn a_caller_that_leaves_stops_the_model_and_frees_the_turn() {
    let (_dir, engine, book, model) = app(silent_after_one()).await;
    let first = after_one(&engine, book).await;
    let second = writing(&engine, book).await.map(drop);
    assert_eq!(second.map_err(|why| why.code), Err(Code::Refused));
    assert_eq!(model.open(), 1);
    drop(first);
    assert_eq!(model.open(), 0);
    assert!(writing(&engine, book).await.is_ok());
}

/// A browser tells that a wish was stopped a moment after it sends the next.
#[tokio::test(start_paused = true)]
async fn a_wish_right_after_a_stop_waits_for_the_stopped_one_to_end() {
    let (_dir, engine, book, _model) = app(silent_after_one()).await;
    let first = after_one(&engine, book).await;
    let stopped = async {
        sleep(Duration::from_millis(500)).await;
        drop(first);
    };
    let (second, ()) = tokio::join!(writing(&engine, book), stopped);
    assert!(second.is_ok());
}

#[tokio::test]
async fn a_failure_after_a_question_is_told_and_ends_the_turn() {
    let (_dir, engine, book, _model) = app(failing_after_one()).await;
    let mut first = after_one(&engine, book).await;
    assert_eq!(next(&mut first).await, Some(Err(Code::NoModel)));
    assert!(writing(&engine, book).await.is_ok());
    assert_eq!(next(&mut first).await, None);
}

#[tokio::test]
async fn the_list_keeps_what_was_written_before_a_failure() {
    let (_dir, engine, book, _model) = app(failing_after_one()).await;
    let made = engine.drafts().propose(&scope(1), book, request()).await;
    assert_eq!(made.map(|made| made.len()), Ok(1));
}

#[tokio::test(start_paused = true)]
async fn the_two_minutes_hold_after_a_question_too() {
    let (_dir, engine, book, model) = app(silent_after_one()).await;
    let mut writing = writing(&engine, book).await.expect("started");
    let began = Instant::now();
    assert_eq!(next(&mut writing).await, Some(Ok(())));
    assert_eq!(next(&mut writing).await, Some(Err(Code::Unavailable)));
    assert_eq!(began.elapsed().as_secs(), 120);
    assert_eq!(model.open(), 0);
    assert_eq!(next(&mut writing).await, None);
}
