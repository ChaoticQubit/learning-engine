use contract::{Grade, Help, Reply, Verdict};

use crate::{CHOICE, Desk, RIGHT, UNCLEAR, WRONG, in_format, judgement, reply, typed};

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
        (guess(1, UNCLEAR), Grade::Again),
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
