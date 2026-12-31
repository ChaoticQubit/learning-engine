use contract::{Grade, Help, Memory, QuestionState, Reading, Reply, Ruling, Timestamp, Verdict};
use feature_study::{Ruled, Study, ToRead};
use gateway_store::Grader;
use testkit::run;
use testkit::samples::id;

use crate::{CHOICE, Desk, RIGHT, UNCLEAR, WRONG, at, in_format, judgement, reply, typed};

const DAY: i64 = 1440;

fn guess(number: u128, text: &str) -> Reply {
    Reply {
        help: Help::Used,
        ..reply(number, 1, text)
    }
}

fn marked(verdict: &Verdict) -> (Grade, bool) {
    (verdict.grade, verdict.right_guess)
}

#[test]
fn a_right_guess_counts_as_forgotten_and_is_told_as_right() {
    let desk = Desk::with(&[typed(1)]);
    let sent = guess(1, RIGHT);
    let verdict = desk.answer(0, &sent).unwrap();
    assert_eq!(marked(&verdict), (Grade::Again, true));
    assert_eq!(desk.answer(5000, &sent).unwrap(), verdict);
    assert_eq!(desk.stored(1).len(), 1);
}

#[test]
fn a_right_option_taken_as_a_guess_is_told_as_right() {
    let desk = Desk::with(&[in_format("choice", CHOICE)]);
    let verdict = desk.answer(0, &guess(1, "0")).unwrap();
    assert_eq!(marked(&verdict), (Grade::Again, true));
}

#[test]
fn only_a_reply_that_matched_is_a_right_guess() {
    let cases = [
        (guess(1, WRONG), Grade::Again),
        (guess(1, UNCLEAR), Grade::Unsure),
        (guess(1, ""), Grade::Again),
        (reply(1, 1, RIGHT), Grade::Good),
        (reply(1, 1, WRONG), Grade::Again),
        (reply(1, 1, UNCLEAR), Grade::Unsure),
    ];
    for (sent, grade) in cases {
        let desk = Desk::with(&[typed(1)]);
        let verdict = desk.answer(0, &sent).unwrap();
        assert_eq!(marked(&verdict), (grade, false), "{sent:?}");
    }
}

#[test]
fn what_the_learner_says_after_a_right_guess_is_not_a_guess() {
    let desk = Desk::with(&[typed(1)]);
    desk.answer(0, &guess(1, RIGHT)).unwrap();
    let verdict = desk.judge(1, &judgement(2, 1, false)).unwrap();
    assert_eq!(marked(&verdict), (Grade::Again, false));
}

fn rule(study: &Study, desk: &Desk, ruling: Ruling) -> Verdict {
    let ruled = Ruled {
        question: id(1),
        answer: id(1),
        id: id(70),
        reading: Reading {
            ruling,
            reason: "You said why.".to_owned(),
        },
    };
    run(study.rule(&desk.scope, at(15 * DAY + 1), ruled)).expect("ruled")
}

/// When a question comes back and what is remembered of it.
type Plan = (Option<Timestamp>, Option<Memory>);

fn plan(desk: &Desk, verdict: &Verdict) -> Plan {
    (verdict.due, desk.memory(1))
}

/// A desk whose reply 1 was a guess that the program cannot match.
fn guessed_unmatched() -> (Desk, Verdict) {
    let desk = Desk::with(&[typed(1)]);
    let verdict = desk.answer(100, &guess(1, UNCLEAR)).expect("graded");
    (desk, verdict)
}

#[test]
fn an_unmatched_guess_is_not_judged_but_counts_as_forgotten() {
    let (desk, verdict) = guessed_unmatched();
    let wrong = Desk::with(&[typed(1)]);
    wrong.answer(100, &reply(1, 1, WRONG)).unwrap();
    assert_eq!(marked(&verdict), (Grade::Unsure, false));
    assert_eq!(desk.memory(1), wrong.memory(1));
    assert_eq!(desk.stored(1)[0].grade, Grade::Again);
    assert_eq!(desk.answer(900, &guess(1, UNCLEAR)).unwrap(), verdict);
    assert_eq!(desk.stored(1).len(), 1);
}

#[test]
fn a_model_rules_on_an_unmatched_guess_and_the_plan_stays() {
    for (ruling, stored) in [
        (Ruling::Right, Grade::Good),
        (Ruling::Partly, Grade::Again),
        (Ruling::Wrong, Grade::Again),
    ] {
        let (desk, before) = guessed_unmatched();
        let kept = plan(&desk, &before);
        let started_again = Study::new(desk.store.clone());
        let open = run(started_again.to_read(&desk.scope, id(1), id(1)));
        assert!(matches!(open, Ok(ToRead::Ask(_))), "{open:?}");
        let judged = rule(&started_again, &desk, ruling);
        assert_eq!(marked(&judged), (Grade::Again, ruling == Ruling::Right));
        assert_eq!(plan(&desk, &judged), kept);
        assert_eq!(desk.stored(1)[1].grade, stored);
        let again = run(started_again.to_read(&desk.scope, id(1), id(1)));
        assert_eq!(again, Ok(ToRead::Judged(judged)));
        assert_eq!(desk.answer(900, &guess(1, UNCLEAR)).unwrap(), before);
    }
}

#[test]
fn the_learner_rules_on_an_unmatched_guess_and_the_plan_stays() {
    for knew in [true, false] {
        let (desk, before) = guessed_unmatched();
        let kept = plan(&desk, &before);
        let judged = desk.judge(101, &judgement(2, 1, knew)).unwrap();
        assert_eq!(marked(&judged), (Grade::Again, knew));
        assert_eq!(plan(&desk, &judged), kept);
        assert_eq!(desk.stored(1)[1].grader, Grader::Learner);
        assert_eq!(desk.judge(900, &judgement(2, 1, knew)).unwrap(), judged);
    }
}

#[test]
fn the_learner_may_say_otherwise_than_the_model_and_the_plan_stays() {
    for (ruling, knew) in [(Ruling::Right, false), (Ruling::Wrong, true)] {
        let (desk, before) = guessed_unmatched();
        let kept = plan(&desk, &before);
        rule(&desk.study, &desk, ruling);
        let said = judgement(2, 1, knew);
        let judged = desk.judge(15 * DAY + 2, &said).unwrap();
        assert_eq!(marked(&judged), (Grade::Again, knew));
        assert_eq!(plan(&desk, &judged), kept);
    }
}

/// Seven lapses, then a right answer, then an unmatched guess as the eighth.
fn worn_out_by_a_guess() -> Desk {
    let desk = Desk::with(&[typed(1)]);
    for turn in 0..15_u32 {
        let text = if turn % 2 == 0 { RIGHT } else { WRONG };
        let sent = reply(u128::from(turn) + 100, 1, text);
        desk.answer(i64::from(turn) * DAY, &sent).expect("graded");
    }
    let verdict = desk.answer(15 * DAY, &guess(1, UNCLEAR)).expect("graded");
    assert!(verdict.needs_rewrite);
    assert_eq!(desk.state(1), QuestionState::Suspended);
    desk
}

#[test]
fn a_guess_that_wears_the_question_out_can_still_be_judged() {
    let desk = worn_out_by_a_guess();
    let ruled = rule(&desk.study, &desk, Ruling::Right);
    assert_eq!(marked(&ruled), (Grade::Again, true));
    let said = judgement(2, 1, false);
    let conceded = desk.judge(15 * DAY + 2, &said).unwrap();
    assert_eq!(marked(&conceded), (Grade::Again, false));
    assert!(conceded.needs_rewrite);
    assert_eq!(desk.state(1), QuestionState::Suspended);

    let desk = worn_out_by_a_guess();
    let said = judgement(2, 1, true);
    let knew = desk.judge(15 * DAY + 1, &said).unwrap();
    assert_eq!(marked(&knew), (Grade::Again, true));
    assert_eq!(desk.state(1), QuestionState::Suspended);
}
