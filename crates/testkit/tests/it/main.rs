use std::future::Future;
use std::pin::pin;
use std::task::{Context, Poll, Waker};

use contract::{PageIndex, Timestamp};
use gateway_store::{JobState, JobStore, LibraryStore, StoreError, StudyStore, Wanted};
use testkit::{MemoryStore, samples};

fn run<F: Future>(future: F) -> F::Output {
    match pin!(future).poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(output) => output,
        Poll::Pending => panic!("a store in memory never waits"),
    }
}

fn at(millis: i64) -> Timestamp {
    Timestamp::from_millis(millis)
}

#[test]
fn keeps_a_book_for_its_learner_only() {
    let store = MemoryStore::default();
    let (mine, other) = (samples::scope(1), samples::scope(2));
    let book = samples::book(1);
    run(store.add_book(&mine, &book, &[samples::page(0, "one")], &[])).unwrap();

    assert_eq!(run(store.book(&mine, book.id)).unwrap(), Some(book.clone()));
    assert_eq!(run(store.book(&other, book.id)).unwrap(), None);
    assert_eq!(
        run(store.page(&mine, book.id, PageIndex::new(0))).unwrap(),
        samples::page(0, "one")
    );
}

#[test]
fn a_refused_call_changes_nothing() {
    let store = MemoryStore::default();
    let scope = samples::scope(1);
    let book = samples::book(1);
    let pages = [samples::page(0, "one"), samples::page(0, "two")];

    let refused = run(store.add_book(&scope, &book, &pages, &[samples::job(1)]));

    assert_eq!(refused, Err(StoreError::Duplicate));
    assert_eq!(run(store.books(&scope)).unwrap(), []);
    assert_eq!(run(store.jobs(&scope)).unwrap(), []);
}

#[test]
fn takes_and_finishes_a_job() {
    let store = MemoryStore::default();
    let scope = samples::scope(1);
    let wanted = Wanted {
        events: true,
        kinds: Vec::new(),
    };
    run(store.add_jobs(&scope, &[samples::job(1)])).unwrap();

    let taken = run(store.take(&wanted, at(10), at(20))).unwrap().unwrap();
    run(store.finish(taken.claim, &[])).unwrap();

    assert_eq!(run(store.jobs(&scope)).unwrap()[0].state, JobState::Done);
}

#[test]
fn asks_a_new_question() {
    let store = MemoryStore::default();
    let scope = samples::scope(1);
    let question = samples::question(1);
    run(store.add_questions(&scope, std::slice::from_ref(&question), &[])).unwrap();
    let answer = samples::answer(1, question.id);

    run(store.record_answer(&scope, &answer, None)).unwrap();

    assert_eq!(
        run(store.due(&scope, at(0), 10)).unwrap(),
        std::slice::from_ref(&question)
    );
    assert_eq!(run(store.answers(&scope, question.id)).unwrap(), [answer]);
}

#[test]
fn makes_one_id_for_each_number() {
    let id = samples::id::<contract::kind::Book>(u128::MAX - 1);

    assert_eq!(id.uuid().as_u128(), u128::MAX - 1);
}
