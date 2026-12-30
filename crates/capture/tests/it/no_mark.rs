use capture::{Frame, PageWords, find_marks};

use crate::page::{LETTER, Page, Stroke, WIDTH, WORDS, draw, underline, words};
use crate::underline::{COUNT, underlined};

/// Fills the box of some words and prints their letters light on it.
fn invert(page: &mut Page, line: usize, span: [usize; 2]) {
    let [left, right] = page.span(line, span);
    for x in left as u32 - 4..right as u32 + 4 {
        let base = page.baseline(line, x as f32);
        for y in (base - 1.6 * LETTER) as u32..(base + 0.6 * LETTER) as u32 {
            let at = (y as usize * WIDTH as usize + x as usize) * 4;
            let shade = 255 - page.pixels[at];
            page.paint(x as f32, y as f32, [shade; 3]);
        }
    }
}

/// Prints some words of a line again in a colour.
fn colour(page: &mut Page, line: usize, span: [usize; 2], shade: [u8; 3]) {
    let [left, right] = page.span(line, span);
    for x in left as u32..=right as u32 {
        let base = page.baseline(line, x as f32);
        for y in (base - 22.0) as u32..=base as u32 {
            let at = (y as usize * WIDTH as usize + x as usize) * 4;
            if page.pixels[at] < 100 {
                page.paint(x as f32, y as f32, shade);
            }
        }
    }
}

/// Prints a line thicker and lets the boxes of its words end at the letters.
fn embolden(page: &mut Page, line: usize) {
    let print = |page: &Page, x: u32, y: u32| page.pixels[((y * WIDTH + x) * 4) as usize] < 100;
    let [left, right] = page.span(line, [0, WORDS - 1]);
    let base = page.baseline(line, left) as u32;
    let near = (left as u32 - 1..=right as u32 + 1)
        .flat_map(|x| (base - 22..=base).map(move |y| (x, y)))
        .filter(|&(x, y)| (x - 1..=x + 1).any(|x| print(page, x, y)));
    for (x, y) in near.collect::<Vec<_>>() {
        page.paint(x as f32, y as f32, [40; 3]);
    }
    for word in &mut page.lines[line].words {
        let [a, b, c, d] = &mut word.corners;
        (a[1], b[1]) = (base as f32 - LETTER, base as f32 - LETTER);
        (c[1], d[1]) = (base as f32 + 1.0, base as f32 + 1.0);
        (a[0], d[0]) = (a[0] - 1.0, d[0] - 1.0);
        (b[0], c[0]) = (b[0] + 1.0, c[0] + 1.0);
    }
}

#[test]
fn thick_print_is_not_taken_for_dark_paper() {
    let mut page = Page::new();
    embolden(&mut page, 3);
    underline(&mut page, 3, [1, 3], Stroke::PENCIL);
    assert_eq!(underlined(&page), [words(3, [1, 3])]);
}

#[test]
fn a_line_that_runs_past_the_text_is_no_mark() {
    let mut page = Page::new();
    draw(&mut page, 5, [10.0, 890.0], Stroke::PENCIL);
    assert_eq!(underlined(&page), []);
}

#[test]
fn a_link_is_no_mark() {
    let blue = [30, 60, 190];
    let mut page = Page::new();
    colour(&mut page, 3, [1, 6], blue);
    let same = Stroke {
        shade: blue,
        ..Stroke::PENCIL
    };
    underline(&mut page, 3, [1, 6], same);
    assert_eq!(underlined(&page), []);
}

#[test]
fn print_in_white_on_black_is_no_mark() {
    let mut page = Page::new();
    invert(&mut page, 4, [0, 6]);
    assert_eq!(underlined(&page), []);
}

#[test]
fn print_that_repeats_from_page_to_page_is_no_mark() {
    let mut page = Page::new();
    underline(&mut page, 0, [0, 2], Stroke::PENCIL);
    let picture = page.picture();
    let frame = Frame {
        picture: &picture,
        lines: &page.lines,
    };
    let furniture: Vec<u32> = words(0, [0, WORDS - 1]).collect();
    let told = PageWords {
        count: COUNT,
        furniture: &furniture,
    };
    assert_eq!(
        find_marks(&[frame], &told)
            .expect("within the limits")
            .len(),
        0
    );
}

#[test]
fn a_pencil_line_that_runs_on_past_both_ends_but_breaks_is_kept() {
    let mut page = Page::new();
    let [_, before] = page.span(5, [0, 4]);
    let [after, _] = page.span(5, [6, 6]);
    draw(&mut page, 5, [10.0, before], Stroke::PENCIL);
    draw(&mut page, 5, [after, 890.0], Stroke::PENCIL);
    let found = underlined(&page);
    let first = found.first().expect("the words over the stroke are marked");
    assert_eq!(first.start, words(5, [0, 0]).start);
    assert!(first.end >= words(5, [0, 4]).end);
}

#[test]
fn words_given_in_another_order_than_they_stand_do_not_end_the_search() {
    let mut page = Page::new();
    underline(&mut page, 5, [1, 4], Stroke::PENCIL);
    for turned in 0..WORDS {
        page.lines[3].words.rotate_left(1);
        page.lines[7].words.swap(0, turned);
        page.lines[1].words.reverse();
        assert_eq!(underlined(&page), [words(5, [1, 4])]);
    }
}
