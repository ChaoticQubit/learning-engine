//! The picture of one part of a page, against the picture of the whole page.

use contract::{LongestSide, Picture};
use gateway_pdf::{Cover, Frame, MOST_COVERS, Part, PartPicture, PdfDocument, PdfError};

use crate::pdf_file::{FIRST, Page, opened, page};

const SIZE: &str = "0 0 200 100";
/// Boxes and a word, so that a shifted or stretched picture differs.
const DRAWN: &str = "0.2 g 20 30 40 25 re f 0.6 g 90 10 50 60 re f 0 g 150 70 10 10 re f";
const WORD: &str = "BT /F1 12 Tf 70 45 Td (Pump) Tj ET";

fn frame(left: f32, top: f32, right: f32, bottom: f32) -> Frame {
    Frame::new(left, top, right, bottom).expect("a frame")
}

fn part(shown: Frame, width: u32, covers: Vec<Cover>) -> Part {
    Part::new(shown, width, covers).expect("a part")
}

fn draw(document: &dyn PdfDocument, part: &Part) -> Picture {
    match document.picture_of(FIRST, part) {
        Ok(PartPicture::Drawn(picture)) => picture,
        other => panic!("not drawn: {other:?}"),
    }
}

fn pixel(picture: &Picture, across: u32, down: u32) -> [u8; 4] {
    let at = (down * picture.width() + across) as usize * 4;
    let bytes = picture.pixels()[at..at + 4].try_into();
    bytes.expect("a pixel")
}

/// The pixels from `left` and `top` on, as wide and high as `size`.
fn cut(whole: &Picture, (left, top): (u32, u32), size: (u32, u32)) -> Vec<u8> {
    let rows = (top..top + size.1).flat_map(|down| (left..left + size.0).map(move |x| (x, down)));
    rows.flat_map(|(across, down)| pixel(whole, across, down))
        .collect()
}

fn same_as_cut(sample: Page, shown: Frame) {
    let document = opened(sample);
    let side = LongestSide::new(800).expect("a side");
    let whole = document.picture(FIRST, side).expect("drawn");

    let made = draw(document.as_ref(), &part(shown, 240, Vec::new()));

    let at = ((shown.left() * 4.0) as u32, (shown.top() * 4.0) as u32);
    assert_eq!((made.width(), made.height()), (240, 160));
    assert!(made.pixels().iter().any(|&byte| byte != 255));
    let wanted = cut(&whole, at, (240, 160));
    let differ = made.pixels().iter().zip(&wanted);
    let differ = differ.filter(|(made, wanted)| made.abs_diff(**wanted) > 2);
    assert_eq!(differ.count(), 0);
}

#[test]
fn a_part_is_what_the_whole_page_shows_there() {
    same_as_cut(
        page(SIZE, format!("{DRAWN} {WORD}")),
        frame(30.0, 20.0, 90.0, 60.0),
    );
}

#[test]
fn a_part_of_a_turned_and_cropped_page_is_what_is_shown_there() {
    let mut sample = page("0 0 240 260", format!("{DRAWN} {WORD}"));
    sample.more = "/Rotate 90 /CropBox [0 0 100 200]";

    same_as_cut(sample, frame(30.0, 40.0, 90.0, 80.0));
}

#[test]
fn a_frame_over_the_edge_is_cut_to_the_page() {
    let document = opened(page(SIZE, DRAWN));
    let shown = frame(150.0, 50.0, 400.0, 300.0);

    let made = draw(document.as_ref(), &part(shown, 500, Vec::new()));

    assert_eq!((made.width(), made.height()), (500, 500));
}

#[test]
fn a_frame_off_the_page_or_too_tall_is_refused() {
    let document = opened(page(SIZE, DRAWN));
    let cases = [
        frame(210.0, 10.0, 220.0, 20.0),
        frame(200.0, 10.0, 220.0, 20.0),
        frame(10.0, 100.0, 20.0, 120.0),
        frame(10.0, 10.0, 11.0, 90.0),
    ];

    for shown in cases {
        let part = part(shown, 1500, Vec::new());
        let refused = document.picture_of(FIRST, &part);
        assert_eq!(refused, Err(PdfError::NoSuchPart), "{shown:?}");
    }
}

#[test]
fn a_part_that_cannot_be_asked_for_is_not_made() {
    let whole = frame(0.0, 0.0, 10.0, 10.0);
    let cover = Cover {
        frame: whole,
        asked: false,
    };

    assert_eq!(Part::new(whole, 0, Vec::new()), None);
    assert_eq!(Part::new(whole, 1501, Vec::new()), None);
    assert_eq!(Part::new(frame(0.0, 0.0, 0.0, 10.0), 10, Vec::new()), None);
    assert_eq!(Part::new(frame(0.0, 5.0, 10.0, 5.0), 10, Vec::new()), None);
    assert_eq!(Part::new(whole, 10, vec![cover; MOST_COVERS + 1]), None);
}

#[test]
fn a_covered_word_leaves_no_trace() {
    let under = frame(68.0, 40.0, 102.0, 60.0);
    let covers = vec![Cover {
        frame: under,
        asked: false,
    }];
    let asked = part(frame(0.0, 0.0, 200.0, 100.0), 800, covers);
    let with = opened(page(SIZE, format!("{DRAWN} {WORD}")));
    let without = opened(page(SIZE, DRAWN));

    let made = draw(with.as_ref(), &asked);

    assert_eq!(made, draw(without.as_ref(), &asked));
    let inside = pixel(&made, 300, 200);
    assert!(inside != [255; 4] && inside[0] == inside[1] && inside[1] == inside[2]);
}

#[test]
fn the_asked_cover_has_a_dark_border_and_the_others_have_none() {
    let cover = |left: f32, asked| Cover {
        frame: frame(left, 20.0, left + 50.0, 40.0),
        asked,
    };
    let covers = vec![cover(40.0, true), cover(10.0, false), cover(120.0, false)];
    let document = opened(page(SIZE, ""));
    let made = draw(
        document.as_ref(),
        &part(frame(0.0, 0.0, 200.0, 100.0), 800, covers),
    );

    let black = [0, 0, 0, 255];
    let other = pixel(&made, 500, 120);
    for (across, down) in [(160, 120), (162, 120), (357, 120), (250, 80), (250, 159)] {
        assert_eq!(pixel(&made, across, down), black, "{across} {down}");
    }
    assert_eq!(pixel(&made, 250, 120), [255; 4]);
    assert_eq!(pixel(&made, 482, 120), other);
    assert_ne!(other, black);
    assert_ne!(other, [255; 4]);
}

#[test]
fn a_cover_outside_the_part_paints_nothing() {
    let cover = Cover {
        frame: frame(150.0, 70.0, 160.0, 80.0),
        asked: true,
    };
    let document = opened(page(SIZE, DRAWN));
    let shown = frame(0.0, 0.0, 100.0, 50.0);

    let covered = draw(document.as_ref(), &part(shown, 400, vec![cover]));

    let plain = draw(document.as_ref(), &part(shown, 400, Vec::new()));
    assert_eq!(covered, plain);
}
