//! What a stranger's book may ask for.

use contract::{PageIndex, PageSize};
use figures::{MOST_CAPTIONS, MOST_FIGURES, Survey};
use gateway_pdf::{Marked, PageMarks};

use crate::frames::{book, found};
use crate::grows::drawing;
use crate::hand::{drawn, page, written};

fn one_figure() -> Marked {
    let caption = written("Figure 1. Two tanks", 100.0, 250.0, 9.0);
    page(vec![caption], drawing(160.0))
}

#[test]
fn a_book_has_no_more_figures_than_allowed() {
    let pages = vec![one_figure(); MOST_FIGURES + 3];
    let found = book(&pages);
    assert_eq!(found.figures.len(), MOST_FIGURES);
}

#[test]
fn a_page_with_too_many_captions_has_no_figures() {
    let captions = |count: usize| {
        let caption = |at: usize| {
            let base = 270.0 + 10.0 * at as f32;
            written(&format!("Figure {}. Pumps", at + 2), 100.0, base, 2.0)
        };
        let mut letters: Vec<_> = (0..count).map(caption).collect();
        letters.push(written("Figure 1. Two tanks", 100.0, 250.0, 9.0));
        page(letters, drawing(160.0))
    };
    assert_eq!(book(&[captions(MOST_CAPTIONS - 1)]).figures.len(), 1);
    assert_eq!(book(&[captions(MOST_CAPTIONS)]).figures, Vec::new());
}

/// One figure and, far below it, `thin` marks to be tried as underlines of a
/// thousand lines that stand at one height.
fn cluttered(thin: u16) -> PageMarks {
    let row = |at: u16| written("a b c d", 20.0 * f32::from(at), 5_000.0, 4.0);
    let mut letters: Vec<_> = (0..1_000).map(row).collect();
    letters.push(written("Figure 1. Two tanks", 100.0, 250.0, 9.0));
    let under = |at: u16| {
        let left = 2.0 * f32::from(at);
        drawn(left, 5_000.5, left + 1.0, 5_001.0)
    };
    let marks = drawing(160.0).into_iter().chain((0..thin).map(under));
    let size = PageSize {
        width: 20_000.0,
        height: 20_000.0,
    };
    let marked = Marked::new(size, letters.concat(), marks.collect());
    PageMarks::Read(marked.expect("a page that can be read"))
}

#[test]
fn a_page_that_asks_for_too_much_work_has_no_figures() {
    assert_eq!(found(&[cluttered(10)]).figures.len(), 1);
    assert_eq!(found(&[cluttered(5_000)]).figures, Vec::new());
}

#[test]
fn the_finder_says_which_page_it_did_not_take() {
    let mut finder = Survey::new().finder();
    let mut took = |page, marks: &PageMarks| finder.page(PageIndex::new(page), marks);
    assert!(took(0, &PageMarks::Read(one_figure())));
    assert!(took(1, &cluttered(10)));
    assert!(!took(2, &cluttered(5_000)));
    assert!(!took(3, &PageMarks::TooMuch));
    assert!(!took(4, &PageMarks::NotOffered));
}
