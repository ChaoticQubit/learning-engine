use std::time::Instant;

use figure_labels::{MOST_FIGURE_WORDS, MOST_LABELS, Refusal, TooMuch, places, still_read};
use gateway_ocr::Reading;

use crate::made::{alone, corners, drawn, frame, reading};

/// `count` words of `wide` by `high` pixels, `across` and `down` apart, sixty in
/// a row.
fn crowd(count: usize, (wide, high): (f32, f32), (across, down): (f32, f32)) -> Reading {
    let lines = (0..count).map(|at| {
        let (column, row) = ((at % 60) as f32, (at / 60) as f32);
        let place = corners(1.0 + column * across, 1.0 + row * down, wide, high);
        alone("ab", place, 1.0)
    });
    reading(lines.collect())
}

/// Words with room around them, words that each touch those around, and words
/// all in one place.
const APART: [(f32, f32); 2] = [(8.0, 4.0), (19.0, 15.0)];
const TOUCHING: [(f32, f32); 2] = [(18.0, 14.0), (19.0, 15.0)];
const ONE_PLACE: [(f32, f32); 2] = [(18.0, 14.0), (0.0, 0.0)];

#[test]
fn the_heaviest_call_ends_in_seconds() {
    let names: Vec<String> = (0..MOST_LABELS)
        .map(|at| format!("{}{at}", "ab".repeat(55)))
        .collect();
    let labels: Vec<&str> = names.iter().map(String::as_str).collect();
    let covered: Vec<_> = labels
        .iter()
        .map(|&label| (label, frame([100.0, 200.0, 700.0, 600.0])))
        .collect();
    for [size, step] in [APART, TOUCHING, ONE_PLACE] {
        let heavy = crowd(MOST_FIGURE_WORDS, size, step);
        let start = Instant::now();
        let placed = places(&heavy, drawn(), &labels).map(|one| one.len());
        let shown = still_read(&heavy, drawn(), &covered).map(|one| one.len());
        let taken = start.elapsed();
        println!("{size:?} {step:?}: {taken:?} {placed:?} {shown:?}");
        let thick = (size, step) == (TOUCHING[0], TOUCHING[1]);
        let answer = if thick { Err(TooMuch) } else { Ok(MOST_LABELS) };
        assert_eq!([placed, shown], [answer; 2]);
        assert!(taken.as_secs() < 30, "{taken:?}");
    }
}

/// A table of numbers is thick with words that each touch those around, and
/// none of its runs is near the labels.
#[test]
fn a_thick_table_of_numbers_is_within_the_bounds() {
    let table = crowd(600, TOUCHING[0], TOUCHING[1]);
    let labels = ["Values remain constant for the rest of the models"];
    let found = places(&table, drawn(), &labels);
    assert_eq!(found, Ok(vec![Err(Refusal::NotFound)]));
    let covered = [(labels[0], frame([100.0, 200.0, 110.0, 210.0]))];
    assert_eq!(still_read(&table, drawn(), &covered), Ok(vec![false]));
}

#[test]
fn a_reading_of_a_page_of_text_is_refused() {
    let heavy = crowd(MOST_FIGURE_WORDS + 1, APART[0], APART[1]);
    assert_eq!(places(&heavy, drawn(), &["ab"]), Err(TooMuch));
    let covered = [("ab", frame([100.0, 200.0, 110.0, 210.0]))];
    assert_eq!(still_read(&heavy, drawn(), &covered), Err(TooMuch));
}
