use capture::{Mark, MarkKind};

use crate::page::{Page, Stroke, highlight, underline, words};
use crate::underline::marks_of;

const YELLOW: [f32; 3] = [1.0, 0.97, 0.45];
const PINK: [f32; 3] = [1.0, 0.62, 0.78];

fn highlighted(line: usize, span: [usize; 2], colour: [f32; 3]) -> Page {
    let mut page = Page::new();
    highlight(&mut page, line, span, colour);
    page
}

fn kinds(marks: &[Mark]) -> Vec<(MarkKind, std::ops::Range<u32>)> {
    marks
        .iter()
        .map(|mark| (mark.kind, mark.words.clone()))
        .collect()
}

#[test]
fn highlighted_words_are_found_in_yellow_and_in_pink() {
    for colour in [YELLOW, PINK] {
        let marks = marks_of(&[&highlighted(3, [1, 4], colour)]);
        assert_eq!(kinds(&marks), [(MarkKind::Highlight, words(3, [1, 4]))]);
        assert!(marks[0].sure > 0.5 && marks[0].sure <= 1.0);
        assert_eq!(marks[0].outline.words.len(), 4);
    }
}

#[test]
fn a_highlight_that_is_also_underlined_is_one_mark() {
    let mut page = highlighted(4, [2, 5], YELLOW);
    underline(&mut page, 4, [2, 5], Stroke::PENCIL);
    let marks = marks_of(&[&page]);
    assert_eq!(kinds(&marks), [(MarkKind::Highlight, words(4, [2, 5]))]);
}

#[test]
fn an_underline_joins_all_highlights_it_runs_through() {
    let mut page = highlighted(3, [1, 2], YELLOW);
    highlight(&mut page, 3, [4, 5], YELLOW);
    underline(&mut page, 3, [1, 5], Stroke::PENCIL);
    let marks = marks_of(&[&page]);
    assert_eq!(kinds(&marks), [(MarkKind::Highlight, words(3, [1, 5]))]);
}

#[test]
fn a_highlight_has_to_show_in_two_of_three_frames() {
    let marked = highlighted(3, [1, 4], YELLOW);
    let blank = Page::new();
    assert_eq!(marks_of(&[&blank, &marked, &blank]), []);
    let twice = marks_of(&[&marked, &blank, &marked]);
    assert_eq!(kinds(&twice), [(MarkKind::Highlight, words(3, [1, 4]))]);
}

#[test]
fn a_yellow_light_over_the_whole_page_is_no_highlight() {
    let mut page = Page::new();
    for pixel in page.pixels.chunks_mut(4) {
        for (channel, part) in pixel.iter_mut().zip(YELLOW) {
            *channel = (f32::from(*channel) * part) as u8;
        }
    }
    assert_eq!(marks_of(&[&page]), []);
}
