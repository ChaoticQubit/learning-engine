mod books;
mod drafting;
mod drafts;
mod failing;
mod fallback;
mod judge;
mod labels;
mod mark_app;
mod mark_counts;
mod mark_failing;
mod mark_probing;
mod mark_reasons;
mod mark_replies;
mod mark_ruling;
mod mark_runs;
mod mark_second;
mod mark_start;
mod mark_tie;
mod mark_turns;
mod mark_writing;
mod marked_book;
mod real_model;
mod score;
mod section_names;
mod warming;
mod writing;

use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicI64, Ordering};

use contract::{
    BookId, Code, Content, Grade, Help, Judgement, NewQuestion, QuestionId, QuestionState, Reply,
    Scope, Timestamp, TypedContent,
};
use engine::{Clock, Engine, Parts};
use gateway_pdf::PdfReader;
use pdf_local::LocalPdf;
use store_sqlite::SqliteStore;
use tempfile::TempDir;
use testkit::samples::{id, scope};

const DAY: i64 = 86_400_000;

#[derive(Default)]
struct Hands(AtomicI64);

impl Clock for Hands {
    fn now(&self) -> Timestamp {
        Timestamp::from_millis(self.0.load(Ordering::SeqCst))
    }
}

fn engine_with(dir: &Path, pdf: Arc<dyn PdfReader>, clock: Arc<Hands>) -> Engine {
    let store = SqliteStore::open(dir.join("db")).expect("a new database");
    Engine::new(Parts {
        store: Arc::new(store),
        pdf,
        clock,
    })
}

fn engine() -> (TempDir, Engine, Arc<Hands>) {
    let dir = TempDir::new().expect("a folder");
    let clock = Arc::new(Hands::default());
    let engine = engine_with(dir.path(), Arc::new(LocalPdf), Arc::clone(&clock));
    (dir, engine, clock)
}

async fn add_pdf(engine: &Engine, pdf: Vec<u8>) -> BookId {
    let (books, learner) = (engine.books(), scope(1));
    let added = books.add(&learner, "A book".into(), pdf.into()).await;
    added.expect("the sample is a book").book.id
}

async fn add_book(engine: &Engine, scope: &Scope, line: &str) -> BookId {
    let pdf = testkit::pdf::of_pages(&[line]);
    let added = engine.books().add(scope, line.to_owned(), pdf.into()).await;
    added.expect("the sample is a book").book.id
}

fn typed(number: u128, book: BookId) -> NewQuestion {
    NewQuestion {
        id: id(number),
        book,
        content: Content::Typed(TypedContent {
            prompt: "capital of France".into(),
            accepted: vec!["Paris".into()],
            wrong: Vec::new(),
        }),
        quotes: Vec::new(),
    }
}

fn reply(number: u128, question: QuestionId, text: &str) -> Reply {
    Reply {
        id: id(number),
        question,
        text: text.into(),
        help: Help::None,
        taken_ms: 900,
    }
}

/// A book about France with one question on it.
async fn book_with_question(engine: &Engine, scope: &Scope) -> (BookId, QuestionId) {
    let book = add_book(engine, scope, "France").await;
    let added = engine.questions().add(scope, typed(5, book)).await;
    (book, added.expect("a good question").id)
}

#[tokio::test]
async fn a_question_is_asked_answered_and_asked_again_when_due() {
    let (_dir, engine, clock) = engine();
    let me = scope(1);
    let (_, asked) = book_with_question(&engine, &me).await;
    let due = engine.study().cards(&me, 10).await.expect("cards");
    assert_eq!((due.cards.len(), due.left_out), (1, 0));
    let verdict = engine.study().answer(&me, &reply(6, asked, "Paris")).await;
    let verdict = verdict.expect("a verdict");
    assert_eq!(verdict.grade, Grade::Good);
    let next = verdict.due.expect("a next time").as_millis();
    assert!(
        engine
            .study()
            .cards(&me, 10)
            .await
            .expect("cards")
            .cards
            .is_empty()
    );
    clock.0.store(next + DAY, Ordering::SeqCst);
    assert_eq!(
        engine
            .study()
            .cards(&me, 10)
            .await
            .expect("cards")
            .cards
            .len(),
        1
    );
}

#[tokio::test]
async fn the_learner_judges_a_reply_the_app_is_unsure_of() {
    let (_dir, engine, _clock) = engine();
    let me = scope(1);
    let (_, asked) = book_with_question(&engine, &me).await;
    let verdict = engine.study().answer(&me, &reply(6, asked, "Lyon")).await;
    assert_eq!(verdict.expect("a verdict").grade, Grade::Unsure);
    let said = Judgement {
        id: id(7),
        question: asked,
        answer: id(6),
        knew: true,
        taken_ms: 100,
    };
    let verdict = engine.study().judge(&me, &said).await;
    assert_eq!(verdict.expect("a verdict").grade, Grade::Good);
}

#[tokio::test]
async fn a_question_is_replaced_accepted_and_rejected() {
    let (_dir, engine, _clock) = engine();
    let me = scope(1);
    let (book, old) = book_with_question(&engine, &me).await;
    let new = engine.questions().replace(&me, old, typed(8, book)).await;
    let new = new.expect("a replacement").id;
    engine.questions().accept(&me, new).await.expect("active");
    let refused = engine
        .questions()
        .accept(&me, old)
        .await
        .expect_err("rejected");
    assert_eq!(refused.code, Code::Refused);
    engine.questions().reject(&me, new).await.expect("rejected");
    let listed = engine.questions().of_book(&me, book).await.expect("a list");
    let rejected = |state| state == QuestionState::Rejected;
    assert!(listed.cards.iter().all(|card| rejected(card.state)));
    assert_eq!((listed.cards.len(), listed.unreadable), (2, 0));
}

#[tokio::test]
async fn what_a_learner_does_not_have_is_not_found() {
    let (_dir, engine, _clock) = engine();
    let nothing = id(9);
    let missing = engine.questions().reject(&scope(1), nothing).await;
    assert_eq!(missing.expect_err("no such question").code, Code::NotFound);
    let answer = engine
        .study()
        .answer(&scope(1), &reply(6, nothing, "x"))
        .await;
    assert_eq!(answer.expect_err("no such question").code, Code::NotFound);
    let cards = engine.study().cards(&scope(1), 0).await;
    assert_eq!(cards.expect_err("no cards at all").code, Code::Refused);
}

#[tokio::test]
async fn an_error_holds_no_path_of_this_machine() {
    let dir = TempDir::new().expect("a folder");
    let damaged = dir.path().join("secret-name");
    std::fs::write(&damaged, "not a database, not even nearly one").expect("a file");
    for path in [dir.path(), damaged.as_path()] {
        let error = Engine::open(path).err().expect("no database");
        assert!(!error.message.contains("secret-name"), "{error}");
        assert!(
            !error.message.contains(&*dir.path().to_string_lossy()),
            "{error}"
        );
    }
}
