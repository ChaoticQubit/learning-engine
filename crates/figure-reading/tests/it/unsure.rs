use figure_reading::{Drawing, End, Language, LineKind, LineQuestion};

use crate::asked::{FORK, PARTS, listed};
use crate::{Line, drawing, reply};

/// The fork as both readings saw it, each with lines of its own added.
fn doubted(parts: [&[&str]; 2], first: &[Line], second: &[Line]) -> Drawing {
    let seen = |parts: &[&str], own: &[Line]| reply(parts, &[&FORK[..], own].concat());
    drawing(&seen(parts[0], first), &seen(parts[1], second))
}

fn asked(drawing: &Drawing) -> Vec<LineQuestion> {
    drawing.questions(Language::English, 7)
}

fn lost_without(questions: &[LineQuestion], gone: &str) -> bool {
    let mut about = questions.iter().filter(|one| one.kind == LineKind::Fails);
    about.any(|one| one.proof.from == "S" && one.proof.other == gone)
}

#[test]
fn counts_a_line_that_one_reading_saw_as_a_way_that_may_be_there() {
    for back in [("C", "B", "to"), ("B", "C", "to"), ("C", "B", "none")] {
        let drawing = doubted([&PARTS, &PARTS], &[back], &[]);
        assert!(!lost_without(&asked(&drawing), "A"), "{back:?}");
    }
}

#[test]
fn takes_a_line_with_contradicting_heads_for_possible_both_ways() {
    let (one, other) = (("B", "C", "to"), ("C", "B", "to"));
    let drawing = doubted([&PARTS, &PARTS], &[one], &[other]);
    let questions = asked(&drawing);
    assert!(!lost_without(&questions, "A"), "{questions:?}");
    let (one, other) = (("B", "D", "to"), ("D", "B", "to"));
    let questions = asked(&doubted([&PARTS, &PARTS], &[one], &[other]));
    assert!(!lost_without(&questions, "A"), "{questions:?}");
    assert!(!lost_without(&questions, "C"), "{questions:?}");
}

#[test]
fn leads_a_way_through_a_part_that_only_a_doubtful_line_names_and_never_names_it() {
    let parts = ["S", "A", "B", "C", "D", "X"];
    let around = [("S", "X", "to"), ("X", "B", "to")];
    let drawing = doubted([&parts, &PARTS], &around, &[]);
    let questions = asked(&drawing);
    assert!(!lost_without(&questions, "A"), "{questions:?}");
    for one in questions {
        let mut named = one
            .options
            .iter()
            .chain([&one.proof.from, &one.proof.other]);
        assert!(named.all(|name| name != "X"), "{one:?}");
    }
}

#[test]
fn finds_that_a_stored_question_fails_once_a_possible_line_is_there() {
    let sure = doubted([&PARTS, &PARTS], &[], &[]);
    let stored = asked(&sure).remove(0);
    assert_eq!(stored.proof.other, "A");
    assert!(!doubted([&PARTS, &PARTS], &[("C", "B", "to")], &[]).check(&stored));
}

#[test]
fn takes_no_plain_line_for_sure_once_any_head_was_seen() {
    let plain = FORK.map(|(from, to, _)| (from, to, "none"));
    let first = [&plain[..], &[("C", "B", "to")]].concat();
    let drawing = drawing(&reply(&PARTS, &first), &reply(&PARTS, &plain));
    assert_eq!(asked(&drawing), []);
}

#[test]
fn reaches_into_a_box_that_only_a_doubtful_line_leads_to() {
    let parts = ["S", "A", "B", "C", "D", "Box"];
    let parts = parts.map(|name| (name, if name == "B" { "Box" } else { "" }));
    let extra = [&FORK[..], &[("S", "Box", "to")]].concat();
    let drawing = drawing(&listed(&parts, &extra), &listed(&parts, &FORK));
    assert!(!lost_without(&asked(&drawing), "A"));
}

#[test]
fn keeps_the_possible_lines_apart_from_the_agreed_ones() {
    let parts = ["S", "A", "B", "C", "D", "X"];
    let drawing = doubted([&parts, &PARTS], &[("S", "X", "to")], &[("C", "B", "to")]);
    let ends: Vec<[End; 2]> = drawing.possible().iter().map(|line| line.ends).collect();
    assert_eq!(drawing.lines().len(), FORK.len());
    assert_eq!(drawing.parts().len(), PARTS.len());
    let [b_c, s_x] = [
        [End::Part(1), End::Part(2)],
        [End::Part(4), End::Unnamed(0)],
    ];
    assert_eq!(ends, [b_c, s_x]);
}

#[test]
fn asks_nothing_when_a_line_could_not_be_placed() {
    let certain = doubted([&PARTS, &PARTS], &[], &[]);
    let stored = asked(&certain);
    assert!(!stored.is_empty());
    let loop_only = doubted([&PARTS, &PARTS], &[("A", "A", "to")], &[]);
    assert_eq!(asked(&loop_only), stored);
    for loose in [("C", "Bee", "to"), ("", "B", "to"), ("C", "B", "maybe")] {
        for (first, second) in [(&[loose][..], &[][..]), (&[][..], &[loose][..])] {
            let drawing = doubted([&PARTS, &PARTS], first, second);
            assert_eq!(asked(&drawing), [], "{loose:?}");
            let holds = |one| drawing.check(one);
            assert!(!stored.iter().any(holds), "{loose:?}");
        }
    }
}
