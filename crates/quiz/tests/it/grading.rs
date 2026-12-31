use contract::{Grade, Help};
use quiz::Quiz;

use crate::{choice, cloze, grade, samples, typed};

fn quizzes(accepted: &str, wrong: &[&str]) -> [Quiz; 2] {
    [
        Quiz::Cloze(cloze(&[accepted], wrong).expect("valid content")),
        Quiz::Typed(typed(&[accepted], wrong).expect("valid content")),
    ]
}

/// Grades the reply as a cloze and as a typed question, without and with help.
fn graded(accepted: &str, wrong: &[&str], reply: &str) -> [[Grade; 2]; 2] {
    quizzes(accepted, wrong)
        .map(|quiz| [Help::None, Help::Used].map(|help| grade(&quiz, reply, help)))
}

const GOOD: [[Grade; 2]; 2] = [[Grade::Good, Grade::Again]; 2];
const UNSURE: [[Grade; 2]; 2] = [[Grade::Unsure, Grade::Again]; 2];
const AGAIN: [[Grade; 2]; 2] = [[Grade::Again; 2]; 2];
const OTHER: [[Grade; 2]; 2] = [[Grade::Again; 2], [Grade::Unsure, Grade::Again]];

#[test]
fn an_accepted_answer_is_good() {
    for (accepted, reply) in [
        ("mitochondria", " Mitochondria. "),
        ("caf\u{e9}", "cafe\u{301}"),
        ("-5", "\u{2212}5"),
        ("Aa", "Aa"),
        ("n!", "n!"),
    ] {
        assert_eq!(graded(accepted, &[], reply), GOOD, "{accepted} {reply}");
    }
}

#[test]
fn a_near_reply_is_left_to_the_learner() {
    for (reply, accepted) in [
        ("sexual", "asexual"),
        ("alkene", "alkane"),
        ("ano", "a\u{f1}o"),
        ("x-1", "x^-1"),
        ("5", "- 5"),
        ("n", "n!"),
        ("xy", "x - y"),
        ("(0,1)", "[0,1]"),
        ("COVID 19", "COVID-19"),
        ("carbon 14", "carbon-14"),
        ("1939 - 1945", "1939\u{2013}1945"),
        ("2.5", "2.50"),
        ("50 %", "50%"),
        ("itis", "-itis"),
        ("Strasse", "Stra\u{df}e"),
        ("coeur", "c\u{153}ur"),
        ("Lodz", "\u{141}\u{f3}d\u{17a}"),
        ("\u{a1}Hola!", "hola"),
        ("aa", "Aa"),
        ("Co", "CO"),
        ("absorbtion", "absorption"),
        ("cell wall", "the cell wall"),
    ] {
        assert_eq!(graded(accepted, &[], reply), UNSURE, "{accepted} {reply}");
        let reversed = graded(reply, &[], accepted);
        assert_eq!(reversed, UNSURE, "{reply} {accepted}");
    }
}

#[test]
fn another_reply_is_again_in_a_cloze_and_unsure_when_typed() {
    for (reply, accepted) in [
        ("four", "4"),
        ("ueber", "\u{fc}ber"),
        ("ADN", "l'ADN"),
        ("car", "cat"),
    ] {
        assert_eq!(graded(accepted, &[], reply), OTHER, "{accepted} {reply}");
    }
}

#[test]
fn blank_and_known_wrong_replies_are_again() {
    for reply in ["", " \n", "?"] {
        assert_eq!(graded("cell", &[], reply), AGAIN, "{reply:?}");
    }
    for (accepted, wrong) in [("asexual", "sexual"), ("sexual", "asexual"), ("Co", "CO")] {
        assert_eq!(
            graded(accepted, &[wrong], wrong),
            AGAIN,
            "{accepted} {wrong}"
        );
        assert_eq!(
            graded(accepted, &[wrong], accepted),
            GOOD,
            "{accepted} {wrong}"
        );
    }
}

#[test]
fn a_slip_in_a_known_wrong_answer_is_any_other_reply() {
    assert_eq!(graded("mitochondria", &["ribosome"], "ribosme"), OTHER);
}

#[test]
fn options_that_differ_at_all_are_different_options() {
    for options in [
        ["AA", "Aa", "aa"],
        ["n", "n!", "n?"],
        ["(0,1)", "[0,1]", "0,1"],
        ["x - y", "xy", "x-y"],
        [",", ";", "."],
        ["every day", "everyday", "Everyday"],
    ] {
        assert!(choice("p", &options, 0).is_ok(), "{options:?}");
    }
    for options in [["a", " a\n"], ["caf\u{e9}", "cafe\u{301}"]] {
        let refused = choice("p", &options, 0).err();
        assert_eq!(
            refused,
            Some(quiz::QuizError::RepeatedOption),
            "{options:?}"
        );
    }
}

#[test]
fn whether_a_reply_matched_is_told_apart_from_the_grade() {
    let [choice, ..] = samples();
    assert!(choice.matches("0"));
    assert!(!choice.matches("1"));
    for quiz in quizzes("mitochondria", &["ribosome"]) {
        assert!(quiz.matches(" Mitochondria. "));
        for reply in ["ribosome", "mitocondria", "", " "] {
            assert!(!quiz.matches(reply), "{reply:?}");
        }
    }
}
