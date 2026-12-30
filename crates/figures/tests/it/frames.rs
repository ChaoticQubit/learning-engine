//! A whole book, fed twice: which frame each caption gets.

use contract::PageIndex;
use figures::{Found, Kind, Survey};
use gateway_pdf::{Letter, Marked, PageMarks};
use testkit::marks::written_up;

use crate::grows::{drawing, paragraph};
use crate::hand::{drawn, frame, page, written};

pub(crate) fn found(pages: &[PageMarks]) -> Found {
    let mut survey = Survey::new();
    for page in pages {
        survey.page(page);
    }
    let mut finder = survey.finder();
    for (at, page) in (0..).zip(pages) {
        finder.page(PageIndex::new(at), page);
    }
    finder.finish()
}

pub(crate) fn book(pages: &[Marked]) -> Found {
    let pages: Vec<PageMarks> = pages.iter().cloned().map(PageMarks::Read).collect();
    found(&pages)
}

/// A page whose caption could name the drawing above it or the one below.
fn between_two() -> Marked {
    let letters = vec![
        paragraph(100.0, 3),
        written("Figure 9. Which one", 100.0, 250.0, 9.0),
        paragraph(350.0, 3),
    ];
    let marks = [drawing(160.0), drawing(260.0)].concat();
    page(letters, marks)
}

fn alone(base: f32, top: f32) -> Marked {
    let caption = written("Figure 1. Two tanks", 100.0, base, 9.0);
    page(vec![paragraph(500.0, 3), caption], drawing(top))
}

#[test]
fn a_figure_has_its_page_number_and_caption() {
    let empty = page(Vec::new(), Vec::new());
    let found = book(&[empty, alone(250.0, 160.0)]);
    let figure = &found.figures[0];
    assert_eq!(figure.page, PageIndex::new(1));
    assert_eq!((figure.kind, figure.label.as_str()), (Kind::Figure, "1"));
    assert_eq!(figure.caption, "Figure 1. Two tanks");
    assert_eq!(figure.frame, frame(100.0, 160.0, 360.0, 220.0));
}

#[test]
fn the_book_shows_on_which_side_its_captions_stand() {
    let under = alone(250.0, 160.0);
    let over = alone(150.0, 165.0);
    let nearer_below = book(&[between_two()]).figures[0].frame.top();
    assert_eq!(nearer_below, 260.0);
    let taught = book(&[between_two(), under.clone(), under.clone()]);
    assert_eq!(taught.figures[0].frame.top(), 160.0);
    assert_eq!(taught.figures.len(), 3);
    let other = book(&[between_two(), over.clone(), over]);
    assert_eq!(other.figures[0].frame.top(), 260.0);
}

#[test]
fn two_captions_never_get_the_same_drawing() {
    let letters = vec![
        written("Figure 1. Above it", 100.0, 150.0, 9.0),
        written("Figure 2. Below it", 100.0, 250.0, 9.0),
        paragraph(400.0, 3),
    ];
    let found = book(&[page(letters, drawing(160.0))]);
    assert_eq!(found.figures.len(), 1);
}

#[test]
fn a_page_that_was_too_much_has_no_figures_and_spoils_nothing() {
    let pages = [
        PageMarks::TooMuch,
        PageMarks::NotOffered,
        PageMarks::Read(alone(250.0, 160.0)),
    ];
    let found = found(&pages);
    let at: Vec<PageIndex> = found.figures.iter().map(|figure| figure.page).collect();
    assert_eq!(at, [PageIndex::new(2)]);
}

#[test]
fn lines_that_repeat_on_one_page_are_no_running_heads() {
    let caption = |at: u8| {
        let left = 30.0 + 200.0 * f32::from(at);
        written(&format!("Figure {}. Pumps", at + 1), left, 60.0, 9.0)
    };
    let letters = (0..3).map(caption).collect();
    let drawn_under = |at: u8| {
        let left = 30.0 + 200.0 * f32::from(at);
        drawn(left, 80.0, left + 100.0, 140.0)
    };
    let found = book(&[page(letters, (0..3).map(drawn_under).collect())]);
    assert_eq!(found.figures.len(), 3);
}

/// A page with a drawing whose caption runs up beside it, and what else is
/// written there.
pub(crate) fn beside_a_sideways_figure(other: Vec<Letter>) -> Marked {
    let caption = written_up("Figure 3. Pumps", 400.0, 600.0, 9.0);
    let marks = vec![drawn(300.0, 450.0, 380.0, 600.0)];
    page(vec![caption, other], marks)
}

/// The sentences said to name the drawing.
fn named_beside_a_sideways_figure(other: Vec<Letter>) -> Vec<String> {
    let found = book(&[beside_a_sideways_figure(other)]);
    assert_eq!(found.figures.len(), 1);
    let mentions = found.figures[0].mentions.iter();
    mentions.map(|mention| mention.sentence.clone()).collect()
}

#[test]
fn an_upright_sentence_is_not_taken_for_a_sideways_caption() {
    let sentence = written("See Figure 3.", 195.0, 400.0, 9.0);
    assert_eq!(named_beside_a_sideways_figure(sentence), ["See Figure 3."]);
}

#[test]
fn a_sideways_sentence_names_a_figure_too() {
    let sentence = written_up("The pump of Figure 3 is old.", 500.0, 600.0, 9.0);
    let said = named_beside_a_sideways_figure(sentence);
    assert_eq!(said, ["The pump of Figure 3 is old."]);
}
