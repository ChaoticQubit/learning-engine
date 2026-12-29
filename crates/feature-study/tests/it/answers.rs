use contract::{Grade, Help, Reply, Timestamp};
use feature_study::{Refusal, StudyError};
use gateway_store::{Grader, QuestionState};

use crate::{Desk, RIGHT, UNCLEAR, WRONG, at, judgement, key, reply, source, typed};

const DAY: i64 = 1440;
const IN_USE: StudyError = StudyError::Refused(Refusal::IdInUse);

#[test]
fn a_right_answer_shows_the_source_and_is_not_due_again_at_once() {
    let desk = Desk::with(&[typed(1)]);
    let verdict = desk.answer(100, &reply(1, 1, RIGHT)).unwrap();
    let (book, quote) = source();
    assert_eq!(verdict.grade, Grade::Good);
    assert_eq!(verdict.solution, RIGHT);
    assert_eq!(verdict.quotes, [quote]);
    assert_eq!(verdict.book, Some(book));
    assert!(verdict.due.unwrap() > at(110));
    assert!(!verdict.needs_rewrite);
    assert_eq!(desk.asked(110), []);
    let saved = desk.stored(1);
    assert_eq!(saved.len(), 1);
    assert_eq!(saved[0].grader, Grader::Exact);
    assert_eq!((saved[0].at, saved[0].taken_ms), (at(100), 1500));
}

#[test]
fn a_wrong_answer_is_due_again_10_minutes_later() {
    let desk = Desk::with(&[typed(1)]);
    let verdict = desk.answer(100, &reply(1, 1, WRONG)).unwrap();
    assert_eq!(verdict.grade, Grade::Again);
    assert_eq!(verdict.due, Some(at(110)));
    assert_eq!(desk.asked(109), []);
    assert_eq!(desk.asked(110), [key(1)]);
}

#[test]
fn saying_nothing_and_having_help_both_mean_again() {
    let desk = Desk::with(&[typed(1), typed(2)]);
    let nothing = desk.answer(0, &reply(1, 1, "")).unwrap();
    assert_eq!(nothing.grade, Grade::Again);
    let helped = Reply {
        help: Help::Used,
        ..reply(2, 2, RIGHT)
    };
    assert_eq!(desk.answer(0, &helped).unwrap().grade, Grade::Again);
}

#[test]
fn an_unsure_answer_waits_for_the_learner() {
    for (knew, grade) in [(true, Grade::Good), (false, Grade::Again)] {
        let desk = Desk::with(&[typed(1)]);
        let unsure = desk.answer(100, &reply(1, 1, UNCLEAR)).unwrap();
        assert_eq!((unsure.grade, unsure.due), (Grade::Unsure, None));
        assert_eq!(desk.asked(100), [key(1)]);
        let judged = desk.judge(101, &judgement(2, 1, knew)).unwrap();
        assert_eq!(judged.grade, grade);
        assert!(judged.due.is_some());
        let last = desk.stored(1).pop().unwrap();
        assert_eq!((last.grader, last.reply.as_str()), (Grader::Learner, ""));
    }
}

#[test]
fn an_unsure_answer_leaves_the_memory_as_it_was() {
    let desk = Desk::with(&[typed(1)]);
    let right = desk.answer(0, &reply(1, 1, RIGHT)).unwrap();
    let unsure = desk.answer(DAY, &reply(2, 1, UNCLEAR)).unwrap();
    assert_eq!(unsure.due, right.due);
}

#[test]
fn a_clock_set_back_does_not_stop_the_learner_or_reorder_the_answers() {
    let desk = Desk::with(&[typed(1)]);
    desk.answer(100, &reply(9, 1, RIGHT)).unwrap();
    let wrong = desk.answer(50, &reply(3, 1, WRONG)).unwrap();
    assert_eq!(wrong.due, Some(at(111)));
    let after = Timestamp::from_millis(at(100).as_millis() + 1);
    assert_eq!(desk.stored(1)[1].at, after);
}

#[test]
fn a_judgement_counts_once_when_the_clock_was_set_back() {
    let desk = Desk::with(&[typed(1)]);
    desk.answer(100, &reply(9, 1, UNCLEAR)).unwrap();
    desk.judge(50, &judgement(3, 1, true)).unwrap();
    let again = desk.judge(50, &judgement(2, 1, true));
    assert_eq!(again, Err(StudyError::Refused(Refusal::NotUnsure)));
    assert_eq!(desk.stored(1).len(), 2);
}

/// Right and wrong by turns, each a day apart, ending with the eighth lapse.
fn forget_eight_times(desk: &Desk) -> Reply {
    let turn_reply = |turn: u32| {
        let text = if turn % 2 == 0 { RIGHT } else { WRONG };
        reply(turn.into(), 1, text)
    };
    for turn in 0..15 {
        let minute = i64::from(turn) * DAY;
        let verdict = desk.answer(minute, &turn_reply(turn)).expect("graded");
        assert!(!verdict.needs_rewrite);
    }
    let eighth = turn_reply(15);
    assert!(
        desk.answer(15 * DAY, &eighth)
            .expect("graded")
            .needs_rewrite
    );
    eighth
}

/// A desk where the eighth lapse has just suspended question 1.
pub(crate) fn worn_out() -> (Desk, Reply) {
    let desk = Desk::with(&[typed(1)]);
    let eighth = forget_eight_times(&desk);
    assert_eq!(desk.state(1), QuestionState::Suspended);
    (desk, eighth)
}

#[test]
fn the_eighth_lapse_suspends_the_question() {
    let (desk, eighth) = worn_out();
    assert_eq!(desk.asked(30 * DAY), []);
    let refused = desk.answer(30 * DAY, &reply(99, 1, RIGHT));
    assert_eq!(refused, Err(StudyError::Refused(Refusal::NotActive)));
    assert!(desk.answer(30 * DAY, &eighth).unwrap().needs_rewrite);
}

#[test]
fn a_repeat_suspends_a_question_that_could_not_be_suspended() {
    let desk = Desk::with(&[typed(1)]);
    let eighth = forget_eight_times(&desk);
    desk.set_state(1, QuestionState::Active);
    desk.answer(30 * DAY, &eighth).unwrap();
    assert_eq!(desk.state(1), QuestionState::Suspended);
    assert_eq!(desk.stored(1).len(), 16);
}

#[test]
fn a_right_answer_keeps_a_question_that_was_taken_back() {
    let desk = Desk::with(&[typed(1)]);
    forget_eight_times(&desk);
    desk.set_state(1, QuestionState::Active);
    desk.answer(30 * DAY, &reply(99, 1, RIGHT)).unwrap();
    assert_eq!(desk.state(1), QuestionState::Active);
    desk.answer(60 * DAY, &reply(100, 1, WRONG)).unwrap();
    assert_eq!(desk.state(1), QuestionState::Suspended);
}

#[test]
fn the_same_reply_later_gives_the_same_verdict_and_changes_nothing() {
    let desk = Desk::with(&[typed(1)]);
    let first = reply(1, 1, WRONG);
    let verdict = desk.answer(100, &first).unwrap();
    assert_eq!(desk.answer(5000, &first).unwrap(), verdict);
    desk.answer(6000, &reply(2, 1, RIGHT)).unwrap();
    assert_eq!(desk.answer(7000, &first).unwrap(), verdict);
    assert_eq!(desk.stored(1).len(), 2);
}

#[test]
fn a_judgement_sent_twice_counts_once() {
    let desk = Desk::with(&[typed(1)]);
    let unsure = reply(1, 1, UNCLEAR);
    let before = desk.answer(100, &unsure).unwrap();
    let said = judgement(2, 1, true);
    let verdict = desk.judge(101, &said).unwrap();
    assert_eq!(desk.judge(900, &said).unwrap(), verdict);
    assert_eq!(desk.answer(900, &unsure).unwrap(), before);
    assert_eq!(desk.stored(1).len(), 2);
}

#[test]
fn a_suspended_question_still_answers_a_repeat() {
    let desk = Desk::with(&[typed(1)]);
    let first = reply(1, 1, RIGHT);
    let verdict = desk.answer(0, &first).unwrap();
    desk.set_state(1, QuestionState::Suspended);
    assert_eq!(desk.answer(10, &first).unwrap(), verdict);
}

#[test]
fn an_id_used_for_something_else_is_refused() {
    let desk = Desk::with(&[typed(1), typed(2)]);
    let first = reply(1, 1, UNCLEAR);
    desk.answer(0, &first).unwrap();
    let others = [
        reply(1, 1, RIGHT),
        reply(1, 2, UNCLEAR),
        Reply {
            taken_ms: 1,
            ..first
        },
    ];
    for other in others {
        assert_eq!(desk.answer(10, &other), Err(IN_USE));
    }
    assert_eq!(desk.judge(10, &judgement(1, 1, true)), Err(IN_USE));
    assert_eq!(desk.stored(1).len(), 1);
    assert_eq!(desk.stored(2), []);
}
