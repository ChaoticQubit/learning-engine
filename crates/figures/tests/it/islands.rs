//! Marks that nearly touch are one island, and rules make tables.

use figures::parts::{Area, Work, islands, lines, tables, without_underlines};

use crate::hand::{drawn, written};

const PAGE: (f32, f32) = (600.0, 800.0);

fn area(left: f32, top: f32, right: f32, bottom: f32) -> Area {
    Area::new(left, top, right, bottom)
}

#[test]
fn marks_that_nearly_touch_are_one_island() {
    let marks = [
        area(50.0, 50.0, 100.0, 80.0),
        area(102.0, 50.0, 150.0, 80.0),
        area(50.0, 200.0, 100.0, 230.0),
    ];
    let found = islands(&marks, PAGE);
    assert_eq!(found, [area(50.0, 50.0, 150.0, 80.0), marks[2]],);
}

#[test]
fn rules_with_the_same_ends_and_lines_between_are_one_table() {
    let rules = [
        area(50.0, 100.0, 400.0, 100.5),
        area(50.0, 140.0, 400.0, 140.5),
        area(50.0, 180.0, 400.0, 180.5),
        area(50.0, 400.0, 200.0, 400.5),
    ];
    let cells = lines(
        &[
            written("Pump 3", 60.0, 120.0, 10.0),
            written("Tank 4", 60.0, 160.0, 10.0),
        ]
        .concat(),
    );
    let found = tables(&rules, &[], &cells, &Work::new());
    assert_eq!(found, [area(50.0, 100.0, 400.0, 180.5)]);
    let caption = area(60.0, 150.0, 300.0, 160.0);
    let parted = tables(&rules, &[caption], &cells, &Work::new());
    assert_eq!(parted, [area(50.0, 100.0, 400.0, 140.5)]);
}

#[test]
fn a_line_under_words_is_no_drawing() {
    let text = lines(&written("four words stand here", 50.0, 100.0, 10.0));
    let under = drawn(50.0, 101.0, 150.0, 101.5);
    let elsewhere = drawn(50.0, 300.0, 150.0, 300.5);
    let left = without_underlines(vec![under, elsewhere], &text, &Work::new());
    assert_eq!(left, [elsewhere]);
}
