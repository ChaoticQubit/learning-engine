use capture::{CaptureError, Frame, PageSpan, PageWords, ReadLine, ReadWord, find_marks, flatten};
use contract::Picture;

use crate::page::{HEIGHT, Page, Stroke, WIDTH, underline, words};
use crate::underline::{COUNT, underlined};

fn refused(lines: &[ReadLine]) -> CaptureError {
    let picture = Page::new().picture();
    let frame = Frame {
        picture: &picture,
        lines,
    };
    flatten(&frame, false).expect_err("such lines are refused")
}

#[test]
fn a_word_read_far_outside_the_picture_is_refused() {
    let mut lines = Page::new().lines;
    lines[2].words[1].corners[1] = [3.0 * WIDTH as f32, 40.0];
    assert_eq!(refused(&lines), CaptureError::Corner);
}

#[test]
fn more_lines_than_a_page_can_hold_are_refused() {
    let line = ReadLine {
        words: Vec::new(),
        ..Page::new().lines[0].clone()
    };
    let lines = vec![line; 1_001];
    assert_eq!(refused(&lines), CaptureError::TooManyLines { lines: 1_001 });
}

#[test]
fn a_line_as_tall_as_half_the_picture_is_passed_over() {
    let mut page = Page::new();
    underline(&mut page, 3, [1, 4], Stroke::PENCIL);
    let mut tall = page.lines[0].clone();
    let foot = HEIGHT as f32 / 2.0;
    tall.corners = [[0.0, 0.0], [800.0, 0.0], [800.0, foot], [0.0, foot]];
    for word in &mut tall.words {
        word.page_words = None;
        word.corners = tall.corners;
    }
    page.lines.push(tall);
    assert_eq!(underlined(&page), [words(3, [1, 4])]);
    let picture = page.picture();
    let frame = Frame {
        picture: &picture,
        lines: &page.lines[9..],
    };
    let all = PageWords {
        count: COUNT,
        furniture: &[],
    };
    assert_eq!(find_marks(&[frame], &all).expect("within the limits"), []);
    assert_eq!(
        flatten(&frame, false).expect("within the limits").picture,
        picture
    );
}

#[test]
fn a_picture_narrower_than_a_block_of_paper_is_read() {
    let picture = Picture::new(40, 600, vec![200; 40 * 600 * 4]).expect("the pixels fill it");
    let corners = [[2.0, 100.0], [38.0, 100.0], [38.0, 170.0], [2.0, 170.0]];
    let word = ReadWord {
        corners,
        page_words: PageSpan::one(0),
    };
    let lines = [ReadLine {
        corners,
        words: vec![word; 3],
    }];
    let frame = Frame {
        picture: &picture,
        lines: &lines,
    };
    let page = PageWords {
        count: 1,
        furniture: &[],
    };
    assert_eq!(find_marks(&[frame], &page).expect("within the limits"), []);
    let flat = flatten(&frame, false).expect("within the limits");
    assert_eq!(flat.picture.width(), 40);
}
