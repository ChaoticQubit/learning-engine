use std::sync::Arc;
use std::sync::atomic::AtomicI64;
use std::time::{Duration, Instant};

use contract::{BookId, BookScore, Code, Grade, QuestionState, Scope, Timestamp};
use engine::{Engine, Parts};
use gateway_store::{Answer, Grader, Question, StudyStore};
use pdf_local::LocalPdf;
use store_sqlite::SqliteStore;
use tempfile::TempDir;
use testkit::samples::{id, scope};

use crate::{DAY, Hands, add_book, book_with_question, engine, reply};

const QUESTIONS: u128 = 2_000;
const ANSWERS: u128 = 10;
const LONGEST: Duration = Duration::from_millis(500);

#[tokio::test]
async fn a_book_the_learner_does_not_have_has_no_score() {
    let (_dir, engine, _) = engine();
    let (book, _) = book_with_question(&engine, &scope(1)).await;
    for (whose, book) in [(scope(1), id(99)), (scope(2), book)] {
        let refused = engine.study().score(&whose, book).await;
        let refused = refused.expect_err("no such book");
        assert_eq!(refused.code, Code::NotFound);
    }
}

#[tokio::test]
async fn a_book_is_scored_as_of_the_time_on_the_clock() {
    let (_dir, engine, _) = engine();
    let me = scope(1);
    let (book, asked) = book_with_question(&engine, &me).await;
    let study = engine.study();
    let answered = study.answer(&me, &reply(6, asked, "Paris")).await;
    answered.expect("a verdict");
    let found = study.score(&me, book).await.expect("a score");
    assert_eq!((found.questions, found.answered, found.due), (1, 1, 0));
    assert_eq!(found.coverage, Some(100));
}

fn written(number: u128, book: BookId) -> Question {
    Question {
        book: Some(book),
        format: "typed".into(),
        content: r#"{"prompt":"p","accepted":["a"],"wrong":[]}"#.into(),
        state: QuestionState::Active,
        ..testkit::samples::question(number)
    }
}

/// The answers of one question, three days apart and every fifth one wrong.
fn history(question: u128) -> impl Iterator<Item = Answer> {
    (0..ANSWERS).map(move |turn| Answer {
        id: id(1 + question * ANSWERS + turn),
        question: id(question),
        concept: None,
        reply: "a".into(),
        grade: if turn % 5 == 4 {
            Grade::Again
        } else {
            Grade::Good
        },
        grader: Grader::Exact,
        taken_ms: 900,
        at: Timestamp::from_millis(turn as i64 * 3 * DAY),
        reading: None,
    })
}

async fn filled(store: &SqliteStore, me: &Scope, book: BookId) {
    let questions: Vec<Question> = (1..=QUESTIONS).map(|n| written(n, book)).collect();
    store
        .add_questions(me, &questions, &[])
        .await
        .expect("saved");
    for answer in (1..=QUESTIONS).flat_map(history) {
        let saved = store.record_answer(me, &answer, None).await;
        saved.expect("saved");
    }
}

/// The part of a score that is spent reading the store.
async fn reading(store: &SqliteStore, me: &Scope, book: BookId) -> Duration {
    let started = Instant::now();
    let questions = store.questions(me, book).await.expect("questions");
    for question in questions {
        store.answers(me, question.id).await.expect("answers");
    }
    started.elapsed()
}

async fn timed(engine: &Engine, me: &Scope, book: BookId) -> (BookScore, Duration) {
    let started = Instant::now();
    let found = engine.study().score(me, book).await.expect("a score");
    (found, started.elapsed())
}

/// How long another request takes that is made while the score is worked out.
async fn meanwhile(engine: &Engine, me: &Scope, book: BookId) -> Duration {
    let (study, whose) = (engine.study(), *me);
    let scoring = tokio::spawn(async move { study.score(&whose, book).await });
    std::thread::sleep(Duration::from_millis(5));
    let started = Instant::now();
    engine.study().cards(me, 1).await.expect("cards");
    let waited = started.elapsed();
    assert!(
        !scoring.is_finished(),
        "the score was done first: {waited:?}"
    );
    scoring.await.expect("no panic").expect("a score");
    waited
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "a measurement: run it alone in a release build"]
async fn a_book_of_2000_questions_is_scored_quickly() {
    let dir = TempDir::new().expect("a folder");
    let store = Arc::new(SqliteStore::open(dir.path().join("db")).expect("a new database"));
    let engine = Engine::new(Parts {
        store: Arc::clone(&store) as _,
        pdf: Arc::new(LocalPdf),
        clock: Arc::new(Hands(AtomicI64::new(60 * DAY))),
    });
    let me = scope(1);
    let book = add_book(&engine, &me, "Large").await;
    filled(&store, &me, book).await;
    let mut worst = Duration::ZERO;
    for _ in 0..5 {
        let (found, taken) = timed(&engine, &me, book).await;
        assert_eq!(found.answered, 2_000);
        let read = reading(&store, &me, book).await;
        println!("score: {taken:?}, of which reading: {read:?}");
        worst = worst.max(taken);
    }
    println!(
        "a second request: {:?}",
        meanwhile(&engine, &me, book).await
    );
    assert!(worst < LONGEST, "{worst:?}");
}
