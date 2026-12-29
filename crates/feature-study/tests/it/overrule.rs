use contract::{Grade, Help, Judgement, Reply, Verdict};
use feature_study::{Refusal, StudyError};
use gateway_store::{Grader, QuestionState};
use testkit::samples::id;

use crate::answers::worn_out;
use crate::{CHOICE, Desk, RIGHT, WRONG, at, in_format, judgement, key, reply, typed};

const DAY: i64 = 1440;
const CLOZE: &str =
    r#"{"before":"ATP is made in the","after":".","accepted":["mitochondria"],"wrong":[]}"#;
const NOT_WAITING: Result<Verdict, StudyError> = Err(StudyError::Refused(Refusal::NotUnsure));
const NOT_ACTIVE: Result<Verdict, StudyError> = Err(StudyError::Refused(Refusal::NotActive));

/// A desk where the app has just marked the answer to question 1 as wrong.
fn marked_wrong() -> Desk {
    let desk = Desk::with(&[typed(1)]);
    desk.answer(100, &reply(1, 1, WRONG)).expect("graded");
    desk
}

fn knew(number: u128) -> Judgement {
    judgement(number, 1, true)
}

#[test]
fn an_overruled_answer_counts_as_if_only_the_judgement_were_there() {
    for (question, text) in [(typed(1), WRONG), (in_format("cloze", CLOZE), "nucleus")] {
        let desk = Desk::with(std::slice::from_ref(&question));
        let wrong = reply(1, 1, text);
        let marked = desk.answer(100, &wrong).unwrap();
        assert_eq!(marked.grade, Grade::Again);
        let judged = desk.judge(101, &knew(2)).unwrap();
        let other = Desk::with(&[question]);
        let only = other.answer(101, &reply(1, 1, RIGHT)).unwrap();
        assert_eq!((judged.grade, judged.due), (Grade::Good, only.due));
        assert_eq!(desk.memory(1), other.memory(1));
        assert_eq!(desk.answer(900, &wrong).unwrap(), marked);
        let saved = desk.stored(1);
        assert_eq!(saved.len(), 2);
        assert_eq!(saved[0].grade, Grade::Again);
        assert_eq!(saved[1].grader, Grader::Learner);
    }
}

#[test]
fn an_overruled_answer_counts_once_and_the_same_judgement_repeats() {
    let desk = marked_wrong();
    let verdict = desk.judge(101, &knew(2)).unwrap();
    assert_eq!(desk.judge(900, &knew(2)).unwrap(), verdict);
    assert_eq!(desk.judge(900, &knew(3)), NOT_WAITING);
    assert_eq!(desk.judge(900, &judgement(4, 1, false)), NOT_WAITING);
    assert_eq!(desk.stored(1).len(), 2);
}

#[test]
fn a_judgement_may_also_agree_with_the_mark() {
    let desk = marked_wrong();
    let judged = desk.judge(101, &judgement(2, 1, false)).unwrap();
    assert_eq!((judged.grade, judged.due), (Grade::Again, Some(at(111))));
}

#[test]
fn a_blank_answer_and_a_choice_cannot_be_overruled() {
    let choice = in_format("choice", CHOICE);
    for (question, text) in [(typed(1), ""), (typed(1), " \n"), (choice, "1")] {
        let desk = Desk::with(&[question]);
        let marked = desk.answer(100, &reply(1, 1, text)).unwrap();
        assert_eq!(marked.grade, Grade::Again);
        assert_eq!(desk.judge(101, &knew(2)), NOT_WAITING, "{text:?}");
        assert_eq!(desk.stored(1).len(), 1);
    }
}

#[test]
fn an_answer_given_with_help_can_be_overruled() {
    let desk = Desk::with(&[typed(1)]);
    let helped = Reply {
        help: Help::Used,
        ..reply(1, 1, RIGHT)
    };
    desk.answer(100, &helped).unwrap();
    assert_eq!(desk.judge(101, &knew(2)).unwrap().grade, Grade::Good);
}

#[test]
fn an_overruled_answer_is_no_lapse_and_leaves_no_wear() {
    let (desk, eighth) = worn_out();
    let judged = desk.judge(15 * DAY + 1, &knew(50)).unwrap();
    assert_eq!((judged.grade, judged.needs_rewrite), (Grade::Good, false));
    assert_eq!(desk.state(1), QuestionState::Active);
    assert_eq!(desk.asked(400 * DAY), [key(1)]);
    assert!(desk.answer(400 * DAY, &eighth).unwrap().needs_rewrite);
    assert_eq!(desk.state(1), QuestionState::Active);
    let next = desk.answer(400 * DAY, &reply(51, 1, WRONG)).unwrap();
    assert!(next.needs_rewrite);
    assert_eq!(desk.state(1), QuestionState::Suspended);
}

#[test]
fn a_judgement_that_agrees_leaves_a_worn_question_aside() {
    let (desk, _) = worn_out();
    let judged = desk.judge(16 * DAY, &judgement(50, 1, false)).unwrap();
    assert!(judged.needs_rewrite);
    assert_eq!(desk.state(1), QuestionState::Suspended);
}

#[test]
fn a_question_worn_out_without_the_answer_stays_aside() {
    let (desk, _) = worn_out();
    desk.set_state(1, QuestionState::Active);
    desk.answer(30 * DAY, &reply(50, 1, RIGHT)).unwrap();
    desk.answer(60 * DAY, &reply(51, 1, WRONG)).unwrap();
    let judged = desk.judge(61 * DAY, &knew(52)).unwrap();
    assert!(judged.needs_rewrite);
    assert_eq!(desk.state(1), QuestionState::Suspended);
}

#[test]
fn a_repeated_judgement_takes_back_a_question_that_was_not_taken_back() {
    let (desk, _) = worn_out();
    let verdict = desk.judge(16 * DAY, &knew(50)).unwrap();
    desk.set_state(1, QuestionState::Suspended);
    assert_eq!(desk.judge(17 * DAY, &knew(50)).unwrap(), verdict);
    assert_eq!(desk.state(1), QuestionState::Active);
}

#[test]
fn a_question_set_aside_for_another_reason_takes_no_judgement() {
    let desk = marked_wrong();
    desk.set_state(1, QuestionState::Suspended);
    assert_eq!(desk.judge(101, &knew(2)), NOT_ACTIVE);
    let (desk, _) = worn_out();
    desk.set_state(1, QuestionState::Draft);
    assert_eq!(desk.judge(16 * DAY, &knew(50)), NOT_ACTIVE);
}

#[test]
fn a_judgement_over_a_mark_counts_once_when_the_clock_was_set_back() {
    let desk = Desk::with(&[typed(1)]);
    desk.answer(100, &reply(9, 1, WRONG)).unwrap();
    let judged = desk.judge(50, &knew(3)).unwrap();
    assert_eq!(desk.judge(50, &knew(2)), NOT_WAITING);
    let saved = desk.stored(1);
    assert_eq!(saved.len(), 2);
    assert!(saved[0].at < saved[1].at);
    assert!(judged.due.unwrap() > at(110));
}

#[test]
fn a_judgement_of_an_answer_that_is_not_the_last_changes_nothing() {
    let desk = marked_wrong();
    desk.answer(200, &reply(2, 1, "chloroplast")).unwrap();
    let saved = desk.stored(1);
    let late = Judgement {
        answer: id(1),
        ..knew(3)
    };
    let refused = Err(StudyError::Refused(Refusal::NotLast));
    assert_eq!(desk.judge_of(201, &late), refused);
    assert_eq!(desk.stored(1), saved);
    assert_eq!(desk.judge(202, &knew(3)).unwrap().grade, Grade::Good);
}
