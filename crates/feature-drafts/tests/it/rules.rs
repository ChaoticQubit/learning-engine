use feature_drafts::{Asked, Dropped, sift};
use serde_json::{Value, json};

use crate::scripted::{EVERY_FORM, PASSAGE, good, reply};

fn why(questions: &[Value]) -> Vec<Option<Dropped>> {
    let json = reply(questions).expect("a reply");
    let asked = Asked {
        passage: PASSAGE,
        forms: &EVERY_FORM,
        coin: &|| true,
    };
    let sifted = sift(asked, &json).expect("the asked shape");
    sifted.into_iter().map(Result::err).collect()
}

fn asking(question: &str) -> Value {
    let mut asked = good();
    asked["question"] = json!(question);
    asked
}

fn choice(answer: &str, wrong: &[&str]) -> Value {
    let mut choice = good();
    choice["kind"] = json!("single_choice");
    choice["answer"] = json!(answer);
    choice["wrong"] = json!(wrong);
    choice
}

#[test]
fn a_question_that_leaves_open_what_it_means_is_dropped() {
    for question in [
        "What do some societies depend on?",
        "What keeps certain people in bounds?",
        "What do various classes share?",
        "What does this keep in bounds?",
        "What is the benefit of these?",
        "What is the advantage of the approach?",
    ] {
        let dropped = why(&[asking(question)]);
        assert_eq!(dropped, [Some(Dropped::Unnamed)], "{question}");
    }
}

#[test]
fn a_question_about_what_the_book_names_is_dropped() {
    for question in [
        "What is mentioned as the fly-wheel of society?",
        "What is described in James as the fly-wheel of society?",
    ] {
        let dropped = why(&[asking(question)]);
        assert_eq!(dropped, [Some(Dropped::PointsAtText)], "{question}");
    }
}

#[test]
fn words_that_only_hold_a_forbidden_word_stay() {
    for question in [
        "What makes James certain of the worth of such a fly-wheel?",
        "What is a wholesome fly-wheel of society?",
    ] {
        assert_eq!(why(&[asking(question)]), [None], "{question}");
    }
}

#[test]
fn options_that_are_equal_or_one_within_the_other_are_dropped() {
    for wrong in [
        &["habit.", "War"][..],
        &["Law", "law"],
        &["the law", "law"],
        &["Habit of mind", "War"],
    ] {
        let dropped = why(&[choice("Habit", wrong)]);
        assert_eq!(dropped, [Some(Dropped::Options)], "{wrong:?}");
    }
}

#[test]
fn options_that_differ_by_a_sign_or_a_point_stay() {
    for (right, wrong) in [
        ("4", &["-4", "40"][..]),
        ("x + y", &["x - y", "x"]),
        ("n", &["n + 1", "n/2"]),
        ("1.5", &["15", "5"]),
        ("50%", &["50", "5%"]),
        ("C++", &["C", "C#"]),
    ] {
        assert_eq!(why(&[choice(right, wrong)]), [None], "{right}");
    }
}

#[test]
fn options_that_are_equal_but_for_spaces_around_a_sign_are_dropped() {
    for (right, wrong) in [("x + y", "X+Y"), ("-4", "-4."), ("1.5", "1.5 ")] {
        let dropped = why(&[choice(right, &[wrong, "War"])]);
        assert_eq!(dropped, [Some(Dropped::Options)], "{right}");
    }
    let hyphened = why(&[choice("self-rule", &["the self-rule", "War"])]);
    assert_eq!(hyphened, [Some(Dropped::Options)]);
}

#[test]
fn a_right_option_that_is_clearly_the_longest_is_dropped() {
    let long = choice("The settled habits of a people", &["Law", "War", "Trade"]);
    assert_eq!(why(&[long]), [Some(Dropped::RightIsLongest)]);
    let near = choice("The force of habit", &["The rule of law", "War"]);
    assert_eq!(why(&[near]), [None]);
}

#[test]
fn a_question_answered_by_yes_or_no_is_dropped() {
    for answer in ["Yes", "no."] {
        let mut asked = good();
        asked["answer"] = json!(answer);
        assert_eq!(why(&[asked]), [Some(Dropped::YesOrNo)], "{answer}");
    }
}
