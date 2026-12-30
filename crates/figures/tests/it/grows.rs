//! A frame grows from the drawing next to its caption.

use figures::LEAST_SIDE;
use figures::parts::{Area, candidates};
use gateway_pdf::{Letter, Mark, MarkKind, Marked};

use crate::hand::{drawn, frame, page, written};

/// Lines of running text, the first on a baseline at `base`.
pub(crate) fn paragraph(base: f32, count: u8) -> Vec<Letter> {
    let text = "the pumps move the water from one tank to the next one and then back";
    (0..count)
        .flat_map(|at| written(text, 50.0, base + 12.0 * f32::from(at), 10.0))
        .collect()
}

pub(crate) fn drawing(top: f32) -> Vec<Mark> {
    vec![
        drawn(100.0, top, 200.0, top + 60.0),
        drawn(202.0, top + 20.0, 260.0, top + 22.0),
        drawn(262.0, top, 360.0, top + 60.0),
    ]
}

fn area(left: f32, top: f32, right: f32, bottom: f32) -> Area {
    Area::new(left, top, right, bottom)
}

fn frames(page: &Marked) -> Vec<(String, bool, Area)> {
    let found = candidates(page, 10.0).into_iter();
    found.map(|one| (one.label, one.above, one.frame)).collect()
}

#[test]
fn a_frame_holds_the_drawing_and_its_labels_and_stops_at_the_text() {
    let letters = vec![
        paragraph(100.0, 3),
        written("inlet", 66.0, 200.0, 8.0),
        written("Figure 4-2. Two tanks", 100.0, 250.0, 9.0),
        paragraph(290.0, 3),
    ];
    let labelled = area(66.0, 160.0, 360.0, 220.0);
    let found = frames(&page(letters, drawing(160.0)));
    assert_eq!(found, [("4-2".to_owned(), true, labelled)]);
}

/// The frame above the caption is the drawing and nothing of these letters.
fn assert_the_drawing_alone(letters: Vec<Vec<Letter>>) {
    let found = frames(&page(letters, drawing(160.0)));
    assert_eq!(found[0].2, area(100.0, 160.0, 360.0, 220.0));
}

#[test]
fn a_heading_is_no_part_of_the_figure() {
    let letters = vec![
        written("3.2 The tanks", 100.0, 150.0, 12.0),
        written("Figure 1. Two tanks", 100.0, 250.0, 9.0),
        paragraph(290.0, 3),
    ];
    assert_the_drawing_alone(letters);
}

#[test]
fn a_frame_stops_at_the_next_caption() {
    let letters = vec![
        written("Figure 1. Two tanks", 100.0, 240.0, 9.0),
        written("Figure 2. Two more", 100.0, 340.0, 9.0),
        paragraph(380.0, 3),
    ];
    let marks = [drawing(160.0), drawing(260.0)].concat();
    let found = frames(&page(letters, marks));
    let above: Vec<Area> = found.iter().filter(|one| one.1).map(|one| one.2).collect();
    let upper = area(100.0, 160.0, 360.0, 220.0);
    assert_eq!(above, [upper, area(100.0, 260.0, 360.0, 320.0)]);
}

#[test]
fn a_table_is_the_rules_under_its_caption() {
    let letters = vec![
        paragraph(100.0, 3),
        written("Table 2. What the pumps move", 100.0, 160.0, 9.0),
        written("Pump 4", 110.0, 186.0, 9.0),
        written("Tank 7", 110.0, 206.0, 9.0),
        paragraph(250.0, 3),
    ];
    let rules = vec![
        drawn(100.0, 170.0, 400.0, 170.5),
        drawn(100.0, 192.0, 400.0, 192.5),
        drawn(100.0, 214.0, 400.0, 214.5),
    ];
    let expected = area(100.0, 170.0, 400.0, 214.5);
    let found = frames(&page(letters, rules));
    assert_eq!(found, [("2".to_owned(), false, expected)]);
}

#[test]
fn a_table_of_words_alone_has_all_its_columns() {
    let row = |base: f32| {
        let cells = [("Pump alpha", 100.0), ("Tank bravo", 300.0)];
        cells.map(|(cell, across)| written(cell, across, base, 9.0))
    };
    let mut letters = vec![written("Table 2. What the pumps move", 100.0, 160.0, 9.0)];
    letters.extend([186.0, 206.0, 226.0].into_iter().flat_map(row));
    letters.push(paragraph(270.0, 3));
    let found = frames(&page(letters, Vec::new()));
    let sides: Vec<(f32, f32)> = found.iter().map(|one| (one.2.left, one.2.right)).collect();
    assert_eq!(sides, [(100.0, 345.0)]);
}

#[test]
fn a_drawing_too_small_is_no_figure() {
    let small = drawn(100.0, 160.0, 100.0 + LEAST_SIDE - 1.0, 180.0);
    let caption = written("Figure 1. A dot", 100.0, 200.0, 9.0);
    let found = frames(&page(vec![caption, paragraph(260.0, 3)], vec![small]));
    assert_eq!(found, Vec::new());
}

fn scan() -> Vec<Mark> {
    vec![Mark {
        kind: MarkKind::Picture,
        frame: frame(0.0, 0.0, 600.0, 800.0),
    }]
}

#[test]
fn the_empty_room_of_a_scanned_page_stops_at_text_beside_it() {
    let beside = "the tanks hold the water that the pumps have moved all day and night";
    let letters = vec![
        paragraph(100.0, 3),
        written(beside, 250.0, 250.0, 10.0),
        written(beside, 250.0, 262.0, 10.0),
        written("Figure 1. A tank", 100.0, 400.0, 9.0),
        paragraph(440.0, 3),
    ];
    let found = frames(&page(letters, scan()));
    assert_eq!((found[0].2.left, found[0].2.right), (50.0, 172.0));
}

#[test]
fn on_a_scanned_page_the_empty_room_by_the_caption_is_the_frame() {
    let letters = vec![
        paragraph(100.0, 3),
        written("Figure 1. A drawing", 100.0, 400.0, 9.0),
        paragraph(440.0, 3),
    ];
    let found = frames(&page(letters, scan()));
    assert_eq!(
        found[0],
        ("1".to_owned(), true, area(50.0, 124.0, 390.0, 394.8))
    );
}

#[test]
fn a_heading_set_off_from_its_number_is_no_part_of_the_figure() {
    let letters = vec![
        written("Figure 1. Two tanks", 100.0, 150.0, 9.0),
        written("2.2", 60.0, 242.0, 10.0),
        written("Types of tanks", 100.0, 242.0, 10.0),
        paragraph(290.0, 3),
    ];
    assert_the_drawing_alone(letters);
}
