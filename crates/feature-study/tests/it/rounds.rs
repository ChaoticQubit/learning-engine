use contract::{Round, Timestamp};
use gateway_store::Part;
use testkit::run;

use crate::{Desk, RIGHT, WRONG, in_format, key, reply, source, typed};
use feature_study::{Refusal, StudyError};

fn whole_book() -> [Part; 1] {
    let (book, _) = source();
    [Part {
        book,
        spans: None,
        marked: false,
    }]
}

impl Desk {
    fn round(&self, minute: i64, limit: u32) -> Result<Round, StudyError> {
        let at = Timestamp::from_millis(minute * 60_000);
        run(self.study.round(&self.scope, at, &whole_book(), limit))
    }

    fn due_date(&self) -> Timestamp {
        self.memory(1).expect("a memory").due()
    }

    /// The numbers of the questions of a round, and its two counts.
    fn drawn(&self, minute: i64) -> (Vec<u128>, u32, u32) {
        let round = self.round(minute, 200).expect("a round");
        let numbers = round
            .cards
            .iter()
            .map(|card| card.question.uuid().as_u128());
        (numbers.collect(), round.total, round.due)
    }
}

/// Question 1 answered right once, at minute 0.
fn once_right() -> Desk {
    let desk = Desk::with(&[typed(1)]);
    desk.answer(0, &reply(11, 1, RIGHT)).expect("graded");
    desk
}

#[test]
fn what_is_not_due_yet_follows_what_is_due() {
    let desk = Desk::with(&[typed(1), typed(2), typed(3)]);
    desk.answer(0, &reply(11, 1, RIGHT)).expect("graded");

    assert_eq!(desk.drawn(1), (vec![2, 3, 1], 3, 2));
}

#[test]
fn a_round_right_after_another_opens_with_what_was_not_just_answered() {
    let desk = Desk::with(&[typed(1), typed(2), typed(3), typed(4)]);
    desk.answer(5000, &reply(11, 1, RIGHT)).expect("graded");
    desk.answer(0, &reply(12, 2, WRONG)).expect("graded");
    desk.answer(9000, &reply(13, 3, RIGHT)).expect("graded");

    let (numbers, ..) = desk.drawn(9001);

    assert_eq!(numbers, [2, 4, 1, 3]);
    assert_eq!(desk.cards(9001, 200).expect("cards").cards.len(), 2);
}

#[test]
fn an_early_right_answer_never_brings_the_next_date_closer() {
    let desk = once_right();
    let mut due = desk.due_date();

    for (number, minute) in [(12, 1), (13, 2), (14, 3000)] {
        desk.answer(minute, &reply(number, 1, RIGHT))
            .expect("graded");
        let next = desk.due_date();
        assert!(next > due, "{next:?} after {due:?}");
        due = next;
    }
}

#[test]
fn an_early_wrong_answer_brings_the_question_back_soon() {
    let desk = once_right();

    desk.answer(60, &reply(12, 1, WRONG)).expect("graded");

    assert_eq!(desk.due_date(), Timestamp::from_millis(70 * 60_000));
    assert_eq!(desk.drawn(70).2, 1);
}

#[test]
fn a_question_that_cannot_be_read_takes_no_place_and_is_counted() {
    let desk = Desk::with(&[in_format("sample", "{}"), typed(2), typed(3)]);

    let round = desk.round(0, 2).expect("a round");

    let asked: Vec<_> = round.cards.iter().map(|card| card.question).collect();
    assert_eq!(asked, [key(2), key(3)]);
    assert_eq!((round.left_out, round.total, round.due), (1, 3, 3));
}

#[test]
fn a_round_holds_1_to_200_cards() {
    let desk = Desk::with(&[typed(1), typed(2)]);
    let refused = Err(StudyError::Refused(Refusal::Limit));

    assert_eq!(desk.round(0, 0), refused);
    assert_eq!(desk.round(0, 201), refused);
    let round = desk.round(0, 1).expect("a round");
    assert_eq!((round.cards.len(), round.total), (1, 2));
}
