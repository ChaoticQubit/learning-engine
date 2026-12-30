use capture::{CaptureError, Flattened, Frame, flatten};
use contract::Picture;

use crate::page::{LETTER, Page, WIDTH};

fn level(page: &Page) -> Flattened {
    let picture = page.picture();
    let frame = Frame {
        picture: &picture,
        lines: &page.lines,
    };
    flatten(&frame, false).expect("a drawn page can be flattened")
}

#[test]
fn a_curved_line_comes_out_level() {
    let page = Page::curved(20.0);
    let flat = level(&page);
    let source_rows: Vec<f32> = [160.0, 300.0, 450.0, 600.0]
        .iter()
        .map(|&x| {
            let row = page.baseline(4, 450.0);
            flat.map.to_source([x, row])[1] - page.baseline(4, x)
        })
        .collect();
    let first = source_rows[0];
    let apart = source_rows.iter().map(|r| (r - first).abs());
    let most = apart.fold(0.0, f32::max);
    assert!(most < 0.25 * LETTER, "left {most} pixels of the bend");
}

#[test]
fn the_map_names_the_pixel_a_flat_one_was_taken_from() {
    let page = Page::curved(20.0);
    let flat = level(&page);
    let dark = |picture: &Picture, x: f32, y: f32| {
        let at = (y.round() as usize * WIDTH as usize + x.round() as usize) * 4;
        picture.pixels()[at] < 130
    };
    let source = page.picture();
    let (mut same, mut all) = (0, 0);
    for x in (110..600).map(|x| x as f32) {
        for y in (200..320).map(|y| y as f32) {
            let [sx, sy] = flat.map.to_source([x, y]);
            all += 1;
            same += u32::from(dark(&flat.picture, x, y) == dark(&source, sx, sy));
        }
    }
    assert!(same * 100 >= all * 97, "{same} of {all} agree");
}

#[test]
fn a_page_without_read_lines_stays_as_it_is() {
    let picture = Page::curved(20.0).picture();
    let frame = Frame {
        picture: &picture,
        lines: &[],
    };
    let flat = flatten(&frame, false).unwrap();
    assert_eq!(flat.picture, picture);
    assert_eq!(flat.map.to_source([40.0, 50.0]), [40.0, 50.0]);
}

#[test]
fn a_picture_too_small_to_read_is_refused() {
    let picture = Picture::new(8, 600, vec![0; 8 * 600 * 4]).unwrap();
    let frame = Frame {
        picture: &picture,
        lines: &[],
    };
    let refused = CaptureError::PictureSize {
        width: 8,
        height: 600,
    };
    assert_eq!(flatten(&frame, false).unwrap_err(), refused);
}

#[test]
fn corners_that_are_no_numbers_and_too_many_words_are_refused() {
    let page = Page::new();
    let picture = page.picture();
    let mut lines = page.lines.clone();
    lines[0].words[0].corners[0][0] = f32::NAN;
    let frame = Frame {
        picture: &picture,
        lines: &lines,
    };
    assert_eq!(flatten(&frame, false).unwrap_err(), CaptureError::Corner);
    let mut crowded = page.lines.clone();
    crowded[0].words = vec![crowded[0].words[1]; 4_001];
    let frame = Frame {
        picture: &picture,
        lines: &crowded,
    };
    let refused = flatten(&frame, false).unwrap_err();
    assert!(matches!(refused, CaptureError::TooManyWords { .. }));
}

#[test]
fn the_map_never_leads_out_of_the_picture() {
    let page = Page::curved(20.0);
    let flat = level(&page);
    let last = (page.picture().height() - 1) as f32;
    for x in (0..WIDTH).map(|x| x as f32) {
        for y in [0.0, 5.0, last - 5.0, last] {
            let [column, row] = flat.map.to_source([x, y]);
            assert!(column == x && (0.0..=last).contains(&row), "{x} {y} {row}");
        }
    }
}

#[test]
fn a_very_tall_picture_is_read_to_its_last_row() {
    let (width, height) = (32, 40_000);
    let pixels = vec![200; (width * height * 4) as usize];
    let picture = Picture::new(width, height, pixels).unwrap();
    let corners = [[4.0, 100.0], [28.0, 100.0], [28.0, 110.0], [4.0, 110.0]];
    let mut line = Page::new().lines[0].clone();
    line.words.truncate(1);
    (line.corners, line.words[0].corners) = (corners, corners);
    let frame = Frame {
        picture: &picture,
        lines: &[line],
    };
    let flat = flatten(&frame, false).unwrap();
    assert_eq!(flat.picture.height(), height);
}
