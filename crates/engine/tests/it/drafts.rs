use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use async_trait::async_trait;
use contract::{BookId, CharRange, Code, DraftsRequest, PageIndex, QuestionKind, Scope, Wanted};
use engine::{Completion, Engine, Model, ModelError, Prompt, Usage};
use tempfile::TempDir;
use tokio::sync::Semaphore;

use crate::{add_book, engine};
use testkit::agreeing;
use testkit::samples::scope;

const LINE: &str = "Habit is the enormous fly-wheel of society";
const REPLY: &str = r#"{"questions":[
{"proof":"the enormous fly-wheel of society","kind":"short",
"question":"What is the fly-wheel of society?","answer":"Habit","wrong":[]},
{"proof":"the enormous fly-wheel of society","kind":"short",
"question":"Which word names people living together?","answer":"Society","wrong":[]}]}"#;

/// A model that answers once the test lets it pass.
struct Gated {
    gate: Semaphore,
    asked: AtomicUsize,
    failing: Option<ModelError>,
}

impl Gated {
    fn new(permits: usize, failing: Option<ModelError>) -> Arc<Self> {
        Arc::new(Self {
            gate: Semaphore::new(permits),
            asked: AtomicUsize::new(0),
            failing,
        })
    }

    async fn called(&self, times: usize) {
        while self.asked.load(Ordering::SeqCst) < times {
            tokio::task::yield_now().await;
        }
    }
}

fn said(json: String) -> Completion {
    Completion {
        json,
        model: "gated".into(),
        usage: Usage::default(),
    }
}

#[async_trait]
impl Model for Gated {
    async fn complete(&self, prompt: &Prompt) -> Result<Completion, ModelError> {
        if let Some(json) = agreeing(prompt, &[REPLY.into()]) {
            return Ok(said(json));
        }
        self.asked.fetch_add(1, Ordering::SeqCst);
        self.gate.acquire().await.expect("never closed").forget();
        match self.failing {
            Some(why) => Err(why),
            None => Ok(said(REPLY.into())),
        }
    }

    async fn ready(&self) -> Result<(), ModelError> {
        self.failing.map_or(Ok(()), Err)
    }
}

/// An engine with `model` and a book of one line that learner 1 holds.
async fn app(model: &Arc<Gated>) -> (TempDir, Engine, BookId) {
    asking(model.clone()).await
}

pub(crate) async fn asking(model: Arc<dyn Model>) -> (TempDir, Engine, BookId) {
    let (dir, engine, _clock) = engine();
    let engine = engine.with_model(model);
    let book = add_book(&engine, &scope(1), LINE).await;
    (dir, engine, book)
}

pub(crate) fn request() -> DraftsRequest {
    let kinds = vec![QuestionKind::Typed];
    DraftsRequest {
        page: PageIndex::new(0),
        range: CharRange::new(0, 42).expect("a range"),
        wanted: Wanted::new(kinds, 2).expect("a fair wish"),
    }
}

async fn ask(engine: &Engine, scope: &Scope, book: BookId) -> Result<usize, Code> {
    let made = engine.drafts().propose(scope, book, request()).await;
    made.map(|made| made.len()).map_err(|why| why.code)
}

#[tokio::test]
async fn without_a_model_nothing_is_proposed_and_the_rest_works() {
    let (_dir, engine, _clock) = engine();
    let book = add_book(&engine, &scope(1), LINE).await;
    assert!(!engine.drafts().model_is_there().await);
    assert_eq!(ask(&engine, &scope(1), book).await, Err(Code::NoModel));
    assert_eq!(engine.books().list(&scope(1)).await.map(|b| b.len()), Ok(1));
}

#[tokio::test]
async fn drafts_hold_the_passage_and_new_ids_and_none_is_saved() {
    let (_dir, engine, book) = app(&Gated::new(9, None)).await;
    assert!(engine.drafts().model_is_there().await);
    let made = engine.drafts().propose(&scope(1), book, request()).await;
    let made = made.expect("two drafts");
    let asked = request();
    let (books, learner) = (engine.books(), scope(1));
    let quote = books.quote(&learner, book, asked.page, asked.range);
    let quote = quote.await.expect("the passage");
    assert_eq!(made.len(), 2);
    assert!(made.iter().all(|new| new.book == book));
    assert!(made.iter().all(|new| new.quotes == [quote.clone()]));
    assert_ne!(made[0].id, made[1].id);
    let saved = engine.questions().of_book(&scope(1), book).await;
    assert_eq!(saved.map(|saved| saved.cards.len()), Ok(0));
    let kept = engine.questions().add(&scope(1), made[0].clone()).await;
    assert_eq!(kept.map(|card| card.id), Ok(made[0].id));
}

#[tokio::test]
async fn another_learner_gets_nothing_of_this_book() {
    let model = Gated::new(9, None);
    let (_dir, engine, book) = app(&model).await;
    let other = scope(2);
    assert_eq!(ask(&engine, &other, book).await, Err(Code::NotFound));
    assert_eq!(model.asked.load(Ordering::SeqCst), 0);
}

#[tokio::test]
async fn one_request_at_a_time_for_each_learner() {
    let model = Gated::new(0, None);
    let (_dir, engine, book) = app(&model).await;
    let other = scope(2);
    let theirs = add_book(&engine, &other, LINE).await;
    let first = running(&engine, scope(1), book);
    model.called(1).await;
    assert_eq!(ask(&engine, &scope(1), book).await, Err(Code::Refused));
    let second = running(&engine, other, theirs);
    model.called(2).await;
    model.gate.add_permits(2);
    assert_eq!(first.await.expect("it ran"), Ok(2));
    assert_eq!(second.await.expect("it ran"), Ok(2));
    asks_again(&model, &engine, book).await;
}

/// Learner 1 is served once more, so nothing of an earlier request holds on.
async fn asks_again(model: &Gated, engine: &Engine, book: BookId) {
    model.gate.add_permits(1);
    assert_eq!(ask(engine, &scope(1), book).await, Ok(2));
}

fn running(
    engine: &Engine,
    scope: Scope,
    book: BookId,
) -> tokio::task::JoinHandle<Result<usize, Code>> {
    let engine = engine.clone();
    tokio::spawn(async move { ask(&engine, &scope, book).await })
}

#[tokio::test]
async fn a_request_that_is_left_frees_the_learner() {
    let model = Gated::new(0, None);
    let (_dir, engine, book) = app(&model).await;
    let left = running(&engine, scope(1), book);
    model.called(1).await;
    left.abort();
    assert!(left.await.is_err());
    asks_again(&model, &engine, book).await;
}

#[tokio::test(start_paused = true)]
async fn a_request_ends_after_two_minutes() {
    let model = Gated::new(0, None);
    let (_dir, engine, book) = app(&model).await;
    let began = tokio::time::Instant::now();
    assert_eq!(ask(&engine, &scope(1), book).await, Err(Code::Unavailable));
    assert_eq!(began.elapsed().as_secs(), 120);
    asks_again(&model, &engine, book).await;
}

#[tokio::test]
async fn a_model_that_is_not_there_has_its_own_code() {
    let cases = [
        (ModelError::Unreachable, Code::NoModel),
        (ModelError::Rejected { status: Some(404) }, Code::NoModel),
        (ModelError::Busy { wait: None }, Code::Unavailable),
    ];
    for (why, code) in cases {
        let (_dir, engine, book) = app(&Gated::new(9, Some(why))).await;
        assert!(!engine.drafts().model_is_there().await);
        assert_eq!(ask(&engine, &scope(1), book).await, Err(code), "{why}");
    }
}

#[test]
fn a_local_ollama_can_be_named() {
    let (_dir, engine, _clock) = engine();
    assert!(engine.with_ollama("some-model:1b".into()).is_ok());
}

#[tokio::test]
async fn a_model_of_ollama_named_for_the_check_writes_no_questions() {
    let (_dir, engine, _clock) = engine();
    let engine = engine.with_ollama_judge("some-model:1b".into());
    let engine = engine.expect("a model on this machine");
    assert!(!engine.drafts().model_is_there().await);
}
