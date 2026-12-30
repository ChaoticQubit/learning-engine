use capture::{MarkKind, PageSpan};

use crate::page::{Page, WORDS, upright, words};
use crate::underline::{marks_of, only};

fn beside(lines: [usize; 2], left: f32, bars: f32) -> Page {
    let mut page = Page::new();
    upright(&mut page, lines, left, bars);
    page
}

fn lines_marked(page: &Page) -> Vec<(MarkKind, std::ops::Range<u32>)> {
    let marks = marks_of(&[page]);
    marks.iter().map(|mark| (mark.kind, only(mark))).collect()
}

fn whole([from, to]: [usize; 2]) -> std::ops::Range<u32> {
    words(from, [0, 0]).start..words(to, [0, WORDS - 1]).end
}

#[test]
fn a_line_in_the_margin_marks_the_lines_beside_it() {
    let marks = marks_of(&[&beside([2, 5], 82.0, 0.0)]);
    assert_eq!(marks.len(), 1);
    assert_eq!(marks[0].kind, MarkKind::MarginLine);
    assert_eq!(only(&marks[0]), whole([2, 5]));
    let [top, foot] = marks[0].outline.stroke.expect("a margin line has a stroke");
    assert!((top[0] - 82.5).abs() < 2.0 && foot[1] - top[1] > 130.0);
    assert!(marks[0].sure > 0.8);
}

#[test]
fn a_bracket_with_ends_towards_the_text_is_a_margin_line() {
    let page = beside([3, 5], 80.0, 9.0);
    assert_eq!(lines_marked(&page), [(MarkKind::MarginLine, whole([3, 5]))]);
}

#[test]
fn an_upright_no_taller_than_a_letter_or_two_is_no_mark() {
    assert_eq!(lines_marked(&beside([4, 4], 82.0, 0.0)), []);
}

#[test]
fn two_equal_uprights_side_by_side_are_a_frame_of_a_picture() {
    let mut page = beside([2, 5], 70.0, 0.0);
    upright(&mut page, [2, 5], 90.0, 0.0);
    assert_eq!(lines_marked(&page), []);
}

#[test]
fn a_margin_line_has_to_show_in_two_of_three_frames() {
    let marked = beside([2, 5], 82.0, 0.0);
    let blank = Page::new();
    assert_eq!(marks_of(&[&blank, &blank, &marked]), []);
    let twice = marks_of(&[&blank, &marked, &marked]);
    assert_eq!(twice.len(), 1);
    assert_eq!(only(&twice[0]), whole([2, 5]));
    assert_eq!(twice[0].outline.frame, 1);
}

#[test]
fn a_short_margin_line_beside_a_long_one_stays_its_own_mark() {
    let mut page = beside([0, 8], 40.0, 0.0);
    upright(&mut page, [3, 4], 82.0, 0.0);
    let found: Vec<_> = lines_marked(&page).into_iter().map(|m| m.1).collect();
    assert_eq!(found, [whole([0, 8]), whole([3, 4])]);
    let marks = marks_of(&[&beside([0, 8], 40.0, 0.0), &page, &page]);
    let shown = marks.iter().map(|mark| {
        let [top, _] = mark.outline.stroke.expect("a margin line has a stroke");
        (mark.outline.frame, (top[0] / 10.0).round() as u32)
    });
    assert_eq!(shown.collect::<Vec<_>>(), [(0, 4), (1, 8)]);
}

#[test]
fn words_beside_one_line_that_are_apart_in_the_page_are_one_mark() {
    let mut page = beside([2, 4], 82.0, 0.0);
    for word in &mut page.lines[8].words {
        word.page_words = None;
    }
    for (at, word) in page.lines[4].words.iter_mut().enumerate() {
        word.page_words = (at < 3).then(|| 60 + at as u32).and_then(PageSpan::one);
    }
    let marks = marks_of(&[&page]);
    assert_eq!(marks.len(), 1);
    assert_eq!(marks[0].words, [whole([2, 3]), 60..63]);
    assert_eq!(marks[0].outline.words.len(), 2 * WORDS + 3);
}
