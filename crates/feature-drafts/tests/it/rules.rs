use feature_drafts::Dropped;
use serde_json::{Value, json};

use crate::dropping::why;
use crate::scripted::good;

fn asking(question: &str) -> Value {
    let mut asked = good();
    asked["question"] = json!(question);
    asked
}

fn choice(answer: &str, wrong: &[&str]) -> Value {
    let mut choice = good();
    choice["kind"] = json!("choice");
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
fn a_right_option_that_is_clearly_the_longest_is_dropped() {
    let long = choice("The settled habits of a people", &["Law", "War", "Trade"]);
    assert_eq!(why(&[long]), [Some(Dropped::RightIsLongest)]);
    let near = choice("The force of habit", &["The rule of law", "War"]);
    assert_eq!(why(&[near]), [None]);
}
