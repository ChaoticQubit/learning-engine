use figure_labels::still_read;
use gateway_ocr::Line;
use gateway_pdf::Frame;

use crate::made::{drawn, frame, line, reading};

/// The pixels 300 to 440 across and 95 to 125 down.
fn cover() -> Frame {
    frame([250.0, 247.5, 320.0, 262.5])
}

fn shows(second: Vec<Line>, label: &str) -> bool {
    let covered = [(label, cover())];
    let shown = still_read(&reading(second), drawn(), &covered).expect("within bounds");
    shown[0]
}

#[test]
fn a_covered_label_that_is_gone_does_not_show() {
    assert!(!shows(Vec::new(), "Policy Engine"));
    let beside = vec![line("Request", (460.0, 100.0))];
    assert!(!shows(beside, "Policy Engine"));
}

#[test]
fn most_of_its_letters_in_or_beside_the_cover_show() {
    let tail = vec![line("Engine", (370.0, 100.0))];
    assert!(shows(tail, "Policy Engine"));
    let beside = vec![line("ngine", (445.0, 100.0))];
    assert!(shows(beside, "Engine"));
    let under = vec![line("Polic", (300.0, 126.0))];
    assert!(shows(under, "Policy"));
}

#[test]
fn pieces_of_several_words_add_up() {
    let pieces = vec![line("Pol Eng", (300.0, 100.0))];
    assert!(shows(pieces, "Policy Engine"));
    let letters = vec![line("P E P", (300.0, 100.0))];
    assert!(shows(letters, "PEP"));
}

#[test]
fn few_of_its_letters_do_not_show() {
    let few = vec![line("Pol", (300.0, 100.0))];
    assert!(!shows(few, "Policy Engine"));
}

#[test]
fn the_whole_label_read_anywhere_shows() {
    let far = vec![line("The policy engine decides", (600.0, 600.0))];
    assert!(shows(far, "Policy Engine"));
    let short = vec![line("B", (900.0, 700.0))];
    assert!(shows(short, "B"));
    let inside = vec![line("Basic", (900.0, 700.0))];
    assert!(!shows(inside, "B"));
}
