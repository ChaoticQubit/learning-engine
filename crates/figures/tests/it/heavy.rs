//! The most a page may hold: a page of text and drawings, which must give its
//! figures, and pages laid out to be slow, which may end by the budget of
//! their work and have none. Times are printed by
//! `cargo test --release -p figures heavy -- --ignored --nocapture`.

use std::time::Instant;

use contract::{PageIndex, PageSize};
use figures::Survey;
use gateway_pdf::{Letter, MOST_LETTERS, MOST_MARKS, Mark, Marked, PageMarks};

use crate::hand::{drawn, written};

const SIDE: f32 = 20_000.0;

/// A spot of a grid with `across` columns, `apart` points from the next.
fn spot(at: usize, across: usize, apart: f32) -> (f32, f32) {
    let (column, row) = (at % across, at / across);
    (10.0 + apart * column as f32, 10.0 + apart * row as f32)
}

/// Fifty captions and then single letters, each a line of its own.
fn letters(count: usize, across: usize, apart: f32, size: f32) -> Vec<Letter> {
    let mut letters: Vec<Letter> = (0..50)
        .flat_map(|at| {
            let (left, base) = spot(at * 7, 20, 900.0);
            written(&format!("Figure {at}. Pumps"), left, base + 500.0, 9.0)
        })
        .collect();
    for at in 0..count - letters.len() {
        let (left, base) = spot(at, across, apart);
        letters.extend(written("x", left, base + 9.0, size));
    }
    letters
}

fn marks(count: usize, across: usize, apart: f32, (width, height): (f32, f32)) -> Vec<Mark> {
    (0..count)
        .map(|at| {
            let (left, top) = spot(at, across, apart);
            drawn(left, top, left + width, top + height)
        })
        .collect()
}

fn pages(part: usize) -> [(&'static str, Vec<Letter>, Vec<Mark>); 5] {
    let (letter_count, mark_count) = (MOST_LETTERS / part, MOST_MARKS / part);
    let spread = || letters(letter_count, 390, 50.0, 4.0);
    [
        (
            "drawings far apart",
            spread(),
            marks(mark_count, 224, 89.0, (2.0, 2.0)),
        ),
        (
            "drawings that all reach each other",
            spread(),
            marks(mark_count, 224, 60.0, (30.0, 30.0)),
        ),
        (
            "rules with the same ends",
            spread(),
            marks(mark_count, 1, 0.3, (400.0, 0.1)),
        ),
        (
            "lines under lines of words",
            spread(),
            marks(mark_count, 390, 50.0, (31.0, 0.5)),
        ),
        (
            "all at one height",
            letters(letter_count, MOST_LETTERS, 0.19, 0.1),
            marks(mark_count, MOST_MARKS, 0.3, (0.2, 0.5)),
        ),
    ]
}

const DRAWINGS: usize = 10;

/// A page as a book would have it, only larger: ten drawings of many strokes,
/// each with its caption, over columns of running text.
fn dense(part: usize, line: &str) -> (Vec<Letter>, Vec<Mark>) {
    let (letter_count, mark_count) = (MOST_LETTERS / part, MOST_MARKS / part);
    let across = |at: usize| 200.0 + 1_900.0 * at as f32;
    let mut letters: Vec<Letter> = (0..DRAWINGS)
        .flat_map(|at| {
            let caption = format!("Figure {}. The pumps", at + 1);
            written(&caption, across(at), 560.0, 9.0)
        })
        .collect();
    let lines = (letter_count - letters.len()) / line.len();
    for at in 0..lines {
        let (column, row) = (at % 14, at / 14);
        let (left, base) = (200.0 + 1_400.0 * column as f32, 800.0 + 12.0 * row as f32);
        letters.extend(written(line, left, base, 10.0));
    }
    let marks = (0..mark_count)
        .map(|at| {
            let (drawing, stroke) = (at % DRAWINGS, at / DRAWINGS);
            let (column, row) = (stroke % 100, stroke / 100);
            let left = across(drawing) + 4.0 * column as f32;
            let top = 200.0 + 6.0 * row as f32;
            drawn(left, top, left + 3.0, top + 5.0)
        })
        .collect();
    (letters, marks)
}

fn timed(letters: Vec<Letter>, marks: Vec<Mark>) -> (f64, usize) {
    let size = PageSize {
        width: SIDE,
        height: SIDE,
    };
    let marked = Marked::new(size, letters, marks).expect("the most a page may hold");
    let page = PageMarks::Read(marked);
    let start = Instant::now();
    let mut survey = Survey::new();
    survey.page(&page);
    let mut finder = survey.finder();
    finder.page(PageIndex::new(0), &page);
    let found = finder.finish();
    (start.elapsed().as_secs_f64() * 1e3, found.figures.len())
}

#[test]
#[ignore = "a measurement, run in release"]
fn the_time_for_the_most_a_page_may_hold() {
    let lines = [
        (
            "a page of text and drawings",
            "the pumps move the water from one tank to the next one and back",
        ),
        (
            "every line names a figure",
            "Figure 3 shows the pumps. Table 2 lists them. See Figure 4 too.",
        ),
    ];
    for (name, line) in lines {
        let [(whole, figures), (halved, half_figures)] = [1, 2].map(|part| {
            let (letters, marks) = dense(part, line);
            timed(letters, marks)
        });
        println!(
            "{name}: {whole:.1} ms, half {halved:.1} ms, figures {figures} and {half_figures}"
        );
        assert_eq!((figures, half_figures), (DRAWINGS, DRAWINGS), "{name}");
    }
    for (full, half) in pages(1).into_iter().zip(pages(2)) {
        let (whole, figures) = timed(full.1, full.2);
        let (halved, _) = timed(half.1, half.2);
        println!(
            "{}: {whole:.1} ms, half {halved:.1} ms, figures {figures}",
            full.0
        );
    }
}
