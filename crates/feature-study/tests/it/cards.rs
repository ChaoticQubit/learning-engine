use contract::{Ask, StudyCard};
use feature_study::{Refusal, StudyError};
use testkit::samples::question;

use crate::{Desk, RIGHT, key, reply, source, typed};

#[test]
fn a_card_shows_what_to_ask_and_nothing_of_the_solution() {
    let desk = Desk::with(&[typed(1)]);
    let found = desk.cards(0, 10).unwrap();
    let card = StudyCard {
        question: key(1),
        book: Some(source().0),
        ask: Ask::Typed {
            prompt: "Which organelle makes ATP?".into(),
        },
    };
    assert_eq!(found.cards, [card]);
    assert_eq!(found.left_out, 0);
}

#[test]
fn a_broken_question_is_left_out_and_counted() {
    let desk = Desk::with(&[typed(1), question(2), typed(3)]);
    let found = desk.cards(0, 10).unwrap();
    let asked: Vec<_> = found.cards.iter().map(|card| card.question).collect();
    assert_eq!(asked, [key(1), key(3)]);
    assert_eq!(found.left_out, 1);
    let refused = desk.answer(0, &reply(1, 2, RIGHT));
    assert!(matches!(refused, Err(StudyError::BadQuestion(_))));
}

#[test]
fn broken_questions_do_not_block_those_after_them() {
    let desk = Desk::with(&[question(1), question(2), typed(3), question(4), typed(5)]);
    assert_eq!(desk.asked(0), [key(3), key(5)]);
    let found = desk.cards(0, 1).unwrap();
    assert_eq!((found.cards.len(), found.cards[0].question), (1, key(3)));
    assert_eq!(found.left_out, 2);
    let found = desk.cards(0, 2).unwrap();
    assert_eq!((found.cards.len(), found.left_out), (2, 3));
}

#[test]
fn only_broken_questions_give_no_card() {
    let found = Desk::with(&[question(1), question(2)]).cards(0, 1);
    let found = found.unwrap();
    assert_eq!((found.cards.len(), found.left_out), (0, 2));
}

#[test]
fn due_questions_come_first_and_the_limit_is_kept() {
    let desk = Desk::with(&[typed(1), typed(2)]);
    desk.answer(0, &reply(1, 2, "ribosome")).unwrap();
    assert_eq!(desk.asked(10), [key(2), key(1)]);
    assert_eq!(desk.cards(10, 1).unwrap().cards.len(), 1);
}

#[test]
fn a_limit_outside_1_to_200_is_refused() {
    let desk = Desk::with(&[typed(1)]);
    for limit in [0, 201] {
        let refused = desk.cards(0, limit).unwrap_err();
        assert_eq!(refused, StudyError::Refused(Refusal::Limit));
    }
}
