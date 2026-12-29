use feature_study::{Refusal, StudyError};
use gateway_store::{Question, QuestionState};
use quiz::QuizError;
use testkit::run;
use testkit::samples::scope;

use crate::{CHOICE, Desk, RIGHT, at, in_format, judgement, reply, typed};

#[test]
fn a_question_that_is_not_active_is_refused() {
    let refused = StudyError::Refused(Refusal::NotActive);
    for state in [QuestionState::Draft, QuestionState::Suspended] {
        let desk = Desk::with(&[Question { state, ..typed(1) }]);
        assert_eq!(desk.answer(0, &reply(1, 1, RIGHT)), Err(refused.clone()));
        assert_eq!(desk.asked(0), []);
        assert_eq!(desk.stored(1), []);
    }
}

#[test]
fn a_right_answer_and_an_empty_log_cannot_be_judged() {
    let desk = Desk::with(&[typed(1)]);
    let refused = Err(StudyError::Refused(Refusal::NotUnsure));
    assert_eq!(desk.judge(0, &judgement(1, 1, true)), refused);
    desk.answer(1, &reply(2, 1, RIGHT)).unwrap();
    assert_eq!(desk.judge(2, &judgement(3, 1, true)), refused);
    assert_eq!(desk.stored(1).len(), 1);
}

#[test]
fn another_learners_question_is_not_found() {
    let desk = Desk::with(&[typed(1)]);
    let other = scope(2);
    let answer = run(desk.study.answer(&other, at(0), &reply(1, 1, RIGHT)));
    assert_eq!(answer, Err(StudyError::NotFound));
    let judged = run(desk.study.judge(&other, at(0), &judgement(2, 1, true)));
    assert_eq!(judged, Err(StudyError::NotFound));
    let cards = run(desk.study.cards(&other, at(0), 10)).unwrap();
    assert!(cards.cards.is_empty());
}

#[test]
fn a_reply_the_format_cannot_take_is_refused_without_repeating_it() {
    let desk = Desk::with(&[in_format("choice", CHOICE)]);
    let refused = desk.answer(0, &reply(1, 1, "secret words")).unwrap_err();
    let expected = Refusal::Reply(QuizError::NotAnOption);
    assert_eq!(refused, StudyError::Refused(expected));
    assert!(!format!("{refused} {refused:?}").contains("secret"));
    assert_eq!(desk.stored(1), []);
}
