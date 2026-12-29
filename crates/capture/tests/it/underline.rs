use std::ops::Range;

use capture::{Frame, Mark, MarkKind, PageWords, find_marks, flatten};

use crate::page::{LINES, Page, Stroke, WORDS, underline, words};

pub(crate) const COUNT: u32 = (LINES * WORDS) as u32;

pub(crate) fn marks_of(pages: &[&Page]) -> Vec<Mark> {
    let pictures: Vec<_> = pages.iter().map(|page| page.picture()).collect();
    let frames: Vec<Frame<'_>> = pictures
        .iter()
        .zip(pages)
        .map(|(picture, page)| Frame {
            picture,
            lines: &page.lines,
        })
        .collect();
    let page = PageWords {
        count: COUNT,
        furniture: &[],
    };
    find_marks(&frames, &page).expect("drawn pages are within the limits")
}

/// The one stretch of words that a mark holds.
pub(crate) fn only(mark: &Mark) -> Range<u32> {
    assert_eq!(mark.words.len(), 1, "one unbroken stretch");
    mark.words[0].clone()
}

pub(crate) fn underlined(page: &Page) -> Vec<Range<u32>> {
    let marks = marks_of(&[page]);
    assert!(marks.iter().all(|mark| mark.kind == MarkKind::Underline));
    marks.iter().map(only).collect()
}

fn page_with(line: usize, span: [usize; 2], stroke: Stroke) -> Page {
    let mut page = Page::new();
    underline(&mut page, line, span, stroke);
    page
}

#[test]
fn a_page_without_marks_gives_none() {
    assert_eq!(underlined(&Page::new()), []);
}

#[test]
fn a_line_under_some_words_is_found() {
    let page = page_with(3, [1, 4], Stroke::PENCIL);
    assert_eq!(underlined(&page), [words(3, [1, 4])]);
}

#[test]
fn a_faint_line_is_found() {
    let faint = Stroke {
        shade: [175; 3],
        ..Stroke::PENCIL
    };
    let page = page_with(4, [2, 5], faint);
    assert_eq!(underlined(&page), [words(4, [2, 5])]);
}

#[test]
fn a_broken_line_is_found_whole() {
    let broken = Stroke {
        broken: 17,
        ..Stroke::PENCIL
    };
    let page = page_with(2, [0, 3], broken);
    assert_eq!(underlined(&page), [words(2, [0, 3])]);
}

#[test]
fn a_line_on_the_feet_of_the_letters_is_found() {
    let touching = Stroke {
        depth: 2.0,
        ..Stroke::PENCIL
    };
    let page = page_with(5, [1, 3], touching);
    assert_eq!(underlined(&page), [words(5, [1, 3])]);
}

#[test]
fn a_line_under_one_word_is_a_mark() {
    let page = page_with(6, [3, 3], Stroke::PENCIL);
    assert_eq!(underlined(&page), [words(6, [3, 3])]);
}

#[test]
fn a_mark_through_two_lines_is_one() {
    let mut page = page_with(2, [4, WORDS - 1], Stroke::PENCIL);
    underline(&mut page, 3, [0, 2], Stroke::PENCIL);
    let through = words(2, [4, WORDS - 1]).start..words(3, [0, 2]).end;
    assert_eq!(underlined(&page), [through]);
}

#[test]
fn a_hole_of_one_word_is_filled() {
    let mut page = page_with(4, [0, 1], Stroke::PENCIL);
    underline(&mut page, 4, [3, 4], Stroke::PENCIL);
    assert_eq!(underlined(&page), [words(4, [0, 4])]);
}

#[test]
fn a_shadow_over_the_page_hides_no_mark_and_makes_none() {
    let mut page = page_with(3, [1, 4], Stroke::PENCIL);
    for (i, pixel) in page.pixels.chunks_mut(4).enumerate() {
        let x = (i % crate::page::WIDTH as usize) as f32 / crate::page::WIDTH as f32;
        let light = 1.0 - 0.45 * (x * 2.0 - 0.6).clamp(0.0, 1.0);
        for channel in &mut pixel[..3] {
            *channel = (f32::from(*channel) * light) as u8;
        }
    }
    assert_eq!(underlined(&page), [words(3, [1, 4])]);
}

#[test]
fn a_mark_on_curved_lines_is_found_after_flattening() {
    let mut page = Page::curved(20.0);
    underline(&mut page, 4, [1, 4], Stroke::PENCIL);
    let picture = page.picture();
    let frame = Frame {
        picture: &picture,
        lines: &page.lines,
    };
    let flat = flatten(&frame, false).expect("a drawn page can be flattened");
    let mut level = Page::new();
    level.pixels = flat.picture.pixels().to_vec();
    assert_eq!(underlined(&level), [words(4, [1, 4])]);
}

#[test]
fn a_mark_tells_where_it_lies_on_the_frame_and_how_sure_it_is() {
    let page = page_with(3, [1, 4], Stroke::PENCIL);
    let marks = marks_of(&[&page]);
    let outline = &marks[0].outline;
    assert_eq!(outline.frame, 0);
    assert_eq!(outline.words.len(), 4);
    assert_eq!(outline.words[0], page.lines[3].words[1].corners);
    assert!(marks[0].sure > 0.5 && marks[0].sure <= 1.0);
}

#[test]
fn a_line_seen_in_two_of_three_frames_is_kept_and_in_one_is_not() {
    let marked = page_with(3, [1, 4], Stroke::PENCIL);
    let blank = Page::new();
    let twice = marks_of(&[&blank, &marked, &marked]);
    assert_eq!(only(&twice[0]), words(3, [1, 4]));
    assert_eq!(twice[0].outline.frame, 0);
    assert_eq!(marks_of(&[&blank, &blank, &marked]).len(), 0);
}
