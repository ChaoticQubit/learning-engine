use std::sync::Arc;

use contract::{NewQuestion, Origin, QuestionState, Scope};
use feature_questions::{Questions, QuestionsError, Refusal};
use gateway_store::{Question, StudyStore};
use testkit::run;
use testkit::samples::{id, question, scope};

use crate::failing_store::{FailingStore, gone};
use crate::{add, asked, book, card, fresh, listed, me, new, states, typed};

fn edited(number: u128) -> NewQuestion {
    NewQuestion {
        content: typed("edited"),
        ..new(number)
    }
}

const REPLACED: [(u128, QuestionState); 2] =
    [(1, QuestionState::Rejected), (2, QuestionState::Active)];

fn replaced() -> Vec<(contract::QuestionId, QuestionState)> {
    REPLACED.map(|(number, state)| (id(number), state)).into()
}

#[test]
fn a_replaced_question_is_not_asked_any_more() {
    let (store, questions) = fresh();
    add(&questions, new(1)).expect("added");
    for _ in 0..2 {
        let made = run(questions.replace(&me(), id(1), edited(2))).expect("replaced");
        assert_eq!(made, card(edited(2), QuestionState::Active));
        assert_eq!(states(&questions), replaced());
        assert_eq!(asked(&store), [id(2)]);
    }
}

#[test]
fn a_replacement_keeps_where_the_question_came_from() {
    let (store, questions) = fresh();
    let old = Question {
        book: Some(book()),
        origin: Origin::BeyondBook,
        state: QuestionState::Draft,
        ..question(1)
    };
    run(store.add_questions(&me(), &[old], &[])).expect("seeded");
    let made = run(questions.replace(&me(), id(1), edited(2))).expect("replaced");
    assert_eq!(made.origin, Origin::BeyondBook);
    assert_eq!(made.state, QuestionState::Active);
}

#[test]
fn a_half_done_replace_is_finished_by_sending_it_again() {
    let (store, questions) = fresh();
    add(&questions, new(1)).expect("added");
    let failing = Questions::new(Arc::new(FailingStore::new(store.clone())));
    let first = run(failing.replace(&me(), id(1), edited(2)));
    assert_eq!(first, Err(QuestionsError::Storage(gone())));
    assert_eq!(asked(&store), [id(1), id(2)]);
    run(failing.replace(&me(), id(1), edited(2))).expect("finished");
    assert_eq!(states(&questions), replaced());
    assert_eq!(asked(&store), [id(2)]);
}

#[test]
fn a_refused_replace_saves_nothing_and_rejects_nothing() {
    let (_, questions) = fresh();
    add(&questions, new(1)).expect("added");
    add(&questions, new(3)).expect("added");
    let replace = |learner: Scope, old, new| run(questions.replace(&learner, id(old), new));
    let refused = |reason| Err(QuestionsError::Refused(reason));
    assert_eq!(replace(me(), 1, edited(1)), refused(Refusal::SameId));
    assert_eq!(replace(me(), 1, new(1)), refused(Refusal::SameId));
    assert_eq!(replace(me(), 1, edited(3)), refused(Refusal::IdInUse));
    assert_eq!(replace(me(), 4, edited(2)), Err(QuestionsError::NotFound));
    assert_eq!(
        replace(scope(2), 1, edited(2)),
        Err(QuestionsError::NotFound)
    );
    let blank = NewQuestion {
        content: typed(" "),
        ..new(2)
    };
    let bad = replace(me(), 1, blank).expect_err("blank prompt");
    assert!(matches!(bad, QuestionsError::BadContent(_)), "{bad:?}");
    run(questions.reject(&me(), id(3))).expect("rejected");
    assert_eq!(replace(me(), 3, edited(2)), refused(Refusal::Rejected));
    let kept = [(1, QuestionState::Active), (3, QuestionState::Rejected)];
    let kept = kept.map(|(number, state)| (id(number), state));
    assert_eq!(states(&questions), kept);
    assert_eq!(listed(&questions).unreadable, 0);
}
