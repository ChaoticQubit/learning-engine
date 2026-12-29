use contract::{Grade, Reading, Ruling, Verdict};
use feature_study::{OwnWords, Refusal, Ruled, StudyError, ToRead};
use gateway_store::Grader;
use testkit::run;
use testkit::samples::id;

use crate::{CHOICE, Desk, RIGHT, UNCLEAR, WRONG, at, in_format, judgement, reply, typed};

fn reading(ruling: Ruling) -> Reading {
    let reason = "You said why.".to_owned();
    Reading { ruling, reason }
}

fn refused(why: Refusal) -> Result<Verdict, StudyError> {
    Err(StudyError::Refused(why))
}

impl Desk {
    fn to_read(&self, answer: u128) -> Result<ToRead, StudyError> {
        run(self.study.to_read(&self.scope, id(1), id(answer)))
    }

    /// A model rules on reply `answer` to question 1 in the row `row`.
    fn rule(&self, answer: u128, row: u128, ruling: Ruling) -> Result<Verdict, StudyError> {
        let ruled = Ruled {
            question: id(1),
            answer: id(answer),
            id: id(row),
            reading: reading(ruling),
        };
        run(self.study.rule(&self.scope, at(101), ruled))
    }
}

/// A desk whose reply 1 to question 1 the app could not tell.
fn unsure() -> Desk {
    let desk = Desk::with(&[typed(1)]);
    desk.answer(100, &reply(1, 1, UNCLEAR)).expect("graded");
    desk
}

#[test]
fn a_model_is_given_the_question_the_book_and_the_reply() {
    let expected = OwnWords {
        question: "Which organelle makes ATP?".to_owned(),
        solution: RIGHT.to_owned(),
        sentence: "Mitochondria make ATP.".to_owned(),
        reply: UNCLEAR.to_owned(),
    };
    assert_eq!(unsure().to_read(1), Ok(ToRead::Ask(expected)));
}

#[test]
fn a_ruling_counts_for_the_plan_and_is_kept_as_it_was_given() {
    for (ruling, grade, knew) in [
        (Ruling::Right, Grade::Good, true),
        (Ruling::Partly, Grade::Again, false),
        (Ruling::Wrong, Grade::Again, false),
    ] {
        let desk = unsure();
        let verdict = desk.rule(1, 2, ruling).expect("ruled");
        assert_eq!(verdict.grade, grade);
        assert_eq!(verdict.reading, Some(reading(ruling)));
        let saved = desk.stored(1);
        assert_eq!(
            (saved[0].grade, saved[0].grader),
            (Grade::Unsure, Grader::Exact)
        );
        assert_eq!(
            (saved[1].grader, &saved[1].reading),
            (Grader::Model, &verdict.reading)
        );
        let by_hand = unsure();
        let said = by_hand.judge(101, &judgement(2, 1, knew)).expect("judged");
        assert_eq!((verdict.due, desk.memory(1)), (said.due, by_hand.memory(1)));
    }
}

#[test]
fn a_second_ruling_gets_the_first_one_and_saves_nothing() {
    let desk = unsure();
    let first = desk.rule(1, 2, Ruling::Right);
    assert_eq!(desk.rule(1, 3, Ruling::Wrong), first);
    assert_eq!(desk.to_read(1), Ok(ToRead::Judged(first.expect("ruled"))));
    assert_eq!(desk.stored(1).len(), 2);
}

#[test]
fn a_ruling_that_comes_after_the_next_reply_changes_nothing() {
    let desk = unsure();
    desk.answer(200, &reply(2, 1, "nucleus")).expect("graded");
    let saved = desk.stored(1);
    assert_eq!(desk.rule(1, 3, Ruling::Right), refused(Refusal::NotLast));
    assert_eq!(desk.stored(1), saved);
}

#[test]
fn a_ruling_after_the_learner_spoke_changes_nothing() {
    let desk = unsure();
    desk.judge(101, &judgement(2, 1, false)).expect("judged");
    assert_eq!(desk.rule(1, 3, Ruling::Right), refused(Refusal::NotUnsure));
    assert_eq!(desk.stored(1).len(), 2);
}

#[test]
fn the_learner_has_the_last_word_both_ways() {
    for (ruling, knew, grade) in [
        (Ruling::Right, false, Grade::Again),
        (Ruling::Wrong, true, Grade::Good),
        (Ruling::Partly, true, Grade::Good),
    ] {
        let desk = unsure();
        desk.rule(1, 2, ruling).expect("ruled");
        let said = desk.judge(102, &judgement(3, 1, knew)).expect("overruled");
        assert_eq!((said.grade, said.reading), (grade, None));
        let graders: Vec<Grader> = desk.stored(1).iter().map(|one| one.grader).collect();
        assert_eq!(graders, [Grader::Exact, Grader::Model, Grader::Learner]);
    }
}

#[test]
fn what_the_app_can_tell_itself_is_never_ruled_on() {
    for (question, text) in [
        (typed(1), RIGHT),
        (typed(1), WRONG),
        (in_format("choice", CHOICE), "1"),
    ] {
        let desk = Desk::with(&[question]);
        desk.answer(100, &reply(1, 1, text)).expect("graded");
        let refused = Err(StudyError::Refused(Refusal::NotUnsure));
        assert_eq!(desk.to_read(1), refused, "{text}");
    }
    assert_eq!(unsure().to_read(9), Err(StudyError::NotFound));
}
