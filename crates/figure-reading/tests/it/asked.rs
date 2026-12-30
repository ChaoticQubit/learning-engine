use figure_reading::{Drawing, Language, LineKind, LineQuestion};
use serde_json::{Value, json};

use crate::{Line, drawing, reply};

pub(crate) fn listed(parts: &[(&str, &str)], lines: &[Line]) -> String {
    let names: Vec<&str> = parts.iter().map(|part| part.0).collect();
    let mut listed: Value = serde_json::from_str(&reply(&names, lines)).unwrap_or_default();
    for (at, (_, outer)) in parts.iter().enumerate() {
        listed["parts"][at]["inside"] = json!(outer);
    }
    listed.to_string()
}

fn drawn(parts: &[(&str, &str)], lines: &[Line]) -> Drawing {
    let reply = listed(parts, lines);
    drawing(&reply, &reply)
}

fn plain(names: &[&'static str], lines: &[Line]) -> Drawing {
    let parts: Vec<(&str, &str)> = names.iter().map(|name| (*name, "")).collect();
    drawn(&parts, lines)
}

fn asked(drawing: &Drawing) -> Vec<LineQuestion> {
    drawing.questions(Language::English, 7)
}

fn told(question: &LineQuestion) -> (LineKind, String, Vec<String>, String) {
    let mut options = question.options.clone();
    let right = options[question.right].clone();
    options.sort();
    (question.kind, question.wording.clone(), options, right)
}

fn named(questions: &[LineQuestion], name: &str) -> bool {
    let mut options = questions.iter().flat_map(|one| &one.options);
    options.any(|option| option == name)
}

pub(crate) const FORK: [Line; 4] = [
    ("S", "A", "to"),
    ("A", "B", "to"),
    ("S", "C", "to"),
    ("C", "D", "to"),
];
pub(crate) const PARTS: [&str; 5] = ["S", "A", "B", "C", "D"];

#[test]
fn asks_what_is_lost_and_what_stands_on_the_way_of_a_fork() {
    let told: Vec<_> = asked(&plain(&PARTS, &FORK)).iter().map(told).collect();
    let lost = "\u{201c}A\u{201d} fails. Following the arrows from \u{201c}S\u{201d}, which of these can no longer be reached?";
    let way = "Following the arrows from \u{201c}S\u{201d} to \u{201c}D\u{201d}, which of these is on every way?";
    let options = |names: [&str; 3]| names.map(String::from).to_vec();
    assert_eq!(
        told,
        [
            (
                LineKind::Fails,
                lost.into(),
                options(["B", "C", "D"]),
                "B".into()
            ),
            (
                LineKind::Way,
                way.into(),
                options(["A", "B", "C"]),
                "C".into()
            ),
        ]
    );
}

#[test]
fn asks_nothing_about_a_drawing_too_small_or_a_star() {
    let chain = [("A", "B", "to"), ("B", "C", "to")];
    assert_eq!(asked(&plain(&["A", "B", "C"], &chain)), []);
    let star = [
        ("S", "A", "to"),
        ("S", "B", "to"),
        ("S", "C", "to"),
        ("S", "D", "to"),
    ];
    assert_eq!(asked(&plain(&PARTS, &star)), []);
}

#[test]
fn asks_of_a_chain_only_what_is_lost_as_no_way_goes_round() {
    let chain = [
        ("A", "B", "to"),
        ("B", "C", "to"),
        ("C", "D", "to"),
        ("D", "E", "to"),
    ];
    let questions = asked(&plain(&["A", "B", "C", "D", "E"], &chain));
    let kinds: Vec<_> = questions.iter().map(|one| one.kind).collect();
    assert_eq!(kinds, [LineKind::Fails]);
}

#[test]
fn asks_about_a_ring_and_about_two_ways_round() {
    let ring = [
        ("A", "B", "to"),
        ("B", "C", "to"),
        ("C", "D", "to"),
        ("D", "E", "to"),
        ("E", "F", "to"),
        ("F", "A", "to"),
    ];
    let ring = plain(&["A", "B", "C", "D", "E", "F"], &ring);
    assert!(!asked(&ring).is_empty());
    assert!(asked(&ring).iter().all(|one| ring.check(one)));
    let round = [
        ("S", "A", "to"),
        ("S", "B", "to"),
        ("A", "G", "to"),
        ("B", "G", "to"),
        ("G", "T", "to"),
    ];
    let questions = asked(&plain(&["S", "A", "B", "G", "T"], &round));
    let told: Vec<_> = questions.iter().map(told).collect();
    let options = ["A", "B", "T"].map(String::from).to_vec();
    let lost = "\u{201c}G\u{201d} fails. Following the arrows from \u{201c}S\u{201d}, which of these can no longer be reached?";
    assert_eq!(told, [(LineKind::Fails, lost.into(), options, "T".into())]);
}

#[test]
fn leaves_an_island_out_of_every_question() {
    let mut lines = FORK.to_vec();
    lines.push(("X", "Y", "to"));
    let mut parts = PARTS.to_vec();
    parts.extend(["X", "Y"]);
    let questions = asked(&plain(&parts, &lines));
    assert!(!questions.is_empty());
    assert!(!named(&questions, "X") && !named(&questions, "Y"));
}

#[test]
fn reads_a_drawing_without_heads_both_ways_and_calls_them_lines() {
    let lines = FORK.map(|(from, to, _)| (to, from, "none"));
    let questions = asked(&plain(&PARTS, &lines));
    assert!(!questions.is_empty());
    let worded = questions
        .iter()
        .all(|one| one.wording.contains("the lines from"));
    assert!(worded);
}

#[test]
fn takes_a_line_without_heads_among_arrows_for_neither_way_nor_no_way() {
    let mut lines = FORK.to_vec();
    lines.push(("B", "C", "none"));
    for question in asked(&plain(&PARTS, &lines)) {
        assert!(
            !question.wording.starts_with("\u{201c}A\u{201d} fails"),
            "{question:?}"
        );
    }
}

#[test]
fn follows_a_line_with_two_heads_both_ways() {
    let mut lines = FORK.to_vec();
    lines.push(("B", "C", "both"));
    let drawing = plain(&PARTS, &lines);
    for question in asked(&drawing) {
        assert!(
            !question.wording.starts_with("\u{201c}A\u{201d} fails"),
            "{question:?}"
        );
    }
}

#[test]
fn never_names_a_part_that_stands_twice() {
    let parts = [
        ("S", ""),
        ("A", ""),
        ("A", ""),
        ("B", ""),
        ("C", ""),
        ("D", ""),
    ];
    let questions = asked(&drawn(&parts, &FORK));
    assert!(!named(&questions, "A"));
    assert!(
        questions
            .iter()
            .all(|one| !one.wording.contains("\u{201c}A\u{201d}"))
    );
    assert!(
        !named(&questions, "B"),
        "no way leads through a part that stands twice"
    );
}

#[test]
fn offers_no_part_that_stands_twice_among_the_wrong_options() {
    let lines = [
        ("S", "A", "to"),
        ("S", "F", "to"),
        ("S", "G", "to"),
        ("S", "C", "to"),
        ("C", "D", "to"),
        ("D", "E", "to"),
    ];
    let mut parts: Vec<(&str, &str)> = ["S", "A", "C", "D", "E", "F", "G"]
        .map(|name| (name, ""))
        .to_vec();
    assert!(named(&asked(&drawn(&parts, &lines)), "A"));
    parts.push(("A", ""));
    let questions = asked(&drawn(&parts, &lines));
    assert!(!questions.is_empty());
    assert!(!named(&questions, "A"));
}

#[test]
fn does_not_call_a_part_lost_that_a_box_around_it_may_still_reach() {
    let parts = [("S", ""), ("A", ""), ("B", "C"), ("C", ""), ("D", "")];
    for question in asked(&drawn(&parts, &FORK)) {
        assert!(
            !question.wording.starts_with("\u{201c}A\u{201d} fails"),
            "{question:?}"
        );
        assert!(
            !question.wording.starts_with("\u{201c}C\u{201d} fails"),
            "{question:?}"
        );
    }
}

#[test]
fn asks_the_same_of_the_same_drawing_listed_in_another_order() {
    let mut parts = PARTS.to_vec();
    let mut lines = FORK.to_vec();
    let first = asked(&plain(&parts, &lines));
    parts.reverse();
    lines.reverse();
    assert_eq!(asked(&plain(&parts, &lines)), first);
}

#[test]
fn orders_only_the_options_by_the_seed() {
    let drawing = plain(&PARTS, &FORK);
    let first: Vec<_> = drawing
        .questions(Language::English, 0)
        .iter()
        .map(told)
        .collect();
    let mut orders = Vec::new();
    for seed in 0..40 {
        let questions = drawing.questions(Language::English, seed);
        assert_eq!(questions.iter().map(told).collect::<Vec<_>>(), first);
        assert!(questions.iter().all(|one| drawing.check(one)));
        orders.push(questions[0].options.clone());
    }
    orders.sort();
    orders.dedup();
    assert!(orders.len() > 1);
}

#[test]
fn finds_that_a_stored_question_no_longer_follows() {
    let drawing = plain(&PARTS, &FORK);
    let question = asked(&drawing).remove(0);
    let mut lines = FORK.to_vec();
    lines.push(("C", "B", "to"));
    assert!(!plain(&PARTS, &lines).check(&question));
    assert!(!plain(&PARTS, &FORK[..3]).check(&question));
    let mut wrong = question.clone();
    wrong.right = (wrong.right + 1) % wrong.options.len();
    assert!(!drawing.check(&wrong));
    let mut twice = question.clone();
    twice.options[0] = twice.options[1].clone();
    assert!(!drawing.check(&twice));
    let mut reworded = question;
    reworded.wording.push('?');
    assert!(!drawing.check(&reworded));
}

#[test]
#[should_panic(expected = "does not follow from the drawing")]
fn stops_at_a_question_that_its_drawing_does_not_bear_out() {
    let drawing = plain(&PARTS, &FORK);
    let mut question = asked(&drawing).remove(0);
    question.right = (question.right + 1) % question.options.len();
    drawing.must_follow(&question);
}
