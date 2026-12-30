mod claims;
mod doubled;
mod empty_pages;
mod labels;
mod marks;
mod marks_limits;
mod outline;
mod outline_file;
mod outline_limits;
mod outline_titles;
mod part;
mod pdf_file;
mod sizes;
mod words;

use contract::{LongestSide, Picture};
use gateway_pdf::{PdfDocument, PdfError};

use pdf_file::{FIRST, Page, document, open, opened, page};

/// A black square of 40 points in the lower left corner of the unturned page.
const SQUARE: &str = "0 0 0 rg 0 0 40 40 re f";

fn picture(shown: &dyn PdfDocument, side: u32) -> Picture {
    let side = LongestSide::new(side).expect("a side in range");
    shown.picture(FIRST, side).expect("a picture")
}

fn pixel(picture: &Picture, x: u32, y: u32) -> [u8; 4] {
    let at = (y * picture.width() + x) as usize * 4;
    picture.pixels()[at..at + 4].try_into().expect("four bytes")
}

/// Which corners are black: top left, top right, bottom left, bottom right.
fn dark_corners(picture: &Picture) -> [bool; 4] {
    let (right, bottom) = (picture.width() - 6, picture.height() - 6);
    [(5, 5), (right, 5), (5, bottom), (right, bottom)]
        .map(|(x, y)| pixel(picture, x, y) == [0, 0, 0, 255])
}

#[test]
fn a_picture_shows_the_page_turned_and_cropped() {
    let cases = [
        ("", (400, 200), [false, false, true, false]),
        ("/Rotate 90", (200, 400), [true, false, false, false]),
        ("/Rotate 180", (400, 200), [false, true, false, false]),
        ("/Rotate 270", (200, 400), [false, false, false, true]),
        ("/Rotate -90", (200, 400), [false, false, false, true]),
        (
            "/CropBox [0 0 100 100]",
            (400, 400),
            [false, false, true, false],
        ),
        (
            "/CropBox [60 0 200 100]",
            (400, 286),
            [false, false, false, false],
        ),
    ];
    for (more, shape, corners) in cases {
        let shown = opened(Page {
            more,
            ..page("0 0 200 100", SQUARE)
        });
        let drawn = picture(shown.as_ref(), 400);
        assert_eq!((drawn.width(), drawn.height()), shape, "{more}");
        assert_eq!(dark_corners(&drawn), corners, "{more}");
    }
}

#[test]
fn the_longest_side_is_the_one_asked_for_and_the_other_is_rounded() {
    let cases = [
        ("0 0 595.276 841.89", 1_000, (707, 1_000)),
        ("0 0 300 200", 100, (100, 67)),
        ("0 0 1000 1", 100, (100, 1)),
    ];
    for (size, side, shape) in cases {
        let drawn = picture(opened(page(size, "")).as_ref(), side);
        assert_eq!((drawn.width(), drawn.height()), shape, "{size}");
    }
    let shown = opened(page("0 0 612.3 791.7", ""));
    for side in 1..=300 {
        assert_eq!(picture(shown.as_ref(), side).height(), side);
    }
}

#[test]
fn an_empty_page_is_white() {
    let drawn = picture(opened(page("0 0 30 30", "")).as_ref(), 30);
    assert!(drawn.pixels().iter().all(|&byte| byte == 255));
}

#[test]
fn a_file_that_is_no_pdf_is_damaged() {
    for bytes in [Vec::new(), b"hello".to_vec(), b"%PDF-1.7\n".to_vec()] {
        assert_eq!(open(bytes).err(), Some(PdfError::Damaged));
    }
}

#[test]
fn a_file_that_needs_a_password_is_locked() {
    let key = "41".repeat(32);
    let trailer = format!(
        "/Encrypt << /Filter /Standard /V 1 /R 2 /O <{key}> /U <{key}> /P -4 >> \
         /ID [<{key}> <{key}>]"
    );
    let bytes = document(&[page("0 0 10 10", "")], &trailer);
    assert_eq!(open(bytes).err(), Some(PdfError::Locked));
}

fn refusals(shown: &dyn PdfDocument, index: u32) -> [Option<PdfError>; 2] {
    let index = contract::PageIndex::new(index);
    let side = LongestSide::new(100).expect("a side in range");
    [shown.words(index).err(), shown.picture(index, side).err()]
}

#[test]
fn a_page_past_the_end_is_not_there() {
    let shown = opened(page("0 0 10 10", ""));
    assert_eq!(shown.page_count(), 1);
    for index in [1, u32::MAX] {
        let error = PdfError::NoSuchPage {
            page: contract::PageIndex::new(index),
            count: 1,
        };
        assert_eq!(refusals(shown.as_ref(), index), [Some(error); 2]);
    }
}

#[test]
fn a_page_of_a_size_that_cannot_be_drawn_is_refused() {
    let endless = format!("0 0 {} 100", "9".repeat(400));
    let sizes = [
        "0 0 100000 100000",
        "0 0 20001 10",
        "0 0 10 20001",
        "0 0 0 100",
        "0 0 100 0",
        endless.leak(),
    ];
    for size in sizes {
        let shown = opened(page(size, SQUARE));
        let refused = [Some(PdfError::PageTooLarge); 2];
        assert_eq!(refusals(shown.as_ref(), 0), refused, "{size}");
    }
    let outside = opened(Page {
        more: "/CropBox [500 500 600 600]",
        ..page("0 0 100 100", "")
    });
    assert_eq!(
        refusals(outside.as_ref(), 0),
        [Some(PdfError::PageTooLarge); 2]
    );
    let largest = opened(page("0 0 20000 20000", SQUARE));
    assert_eq!(picture(largest.as_ref(), 50).width(), 50);
}

/// Opens the bytes and reads every page; only a panic would end the test.
fn read_all(bytes: Vec<u8>) {
    if let Ok(shown) = open(bytes) {
        for index in 0..shown.page_count() {
            refusals(shown.as_ref(), index);
        }
    }
}

#[test]
fn random_bytes_never_panic() {
    let mut seed = 0x9e37_79b9_7f4a_7c15_u64;
    let mut next = move || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed.to_le_bytes()
    };
    for length in (0..400).step_by(7) {
        let noise: Vec<u8> = (0..length).flat_map(|_| next()).collect();
        read_all([b"%PDF-1.7\n".as_slice(), &noise].concat());
        read_all(noise);
    }
}

#[test]
fn a_file_cut_short_never_panics() {
    let text = "BT /F1 12 Tf 10 50 Td (cut short) Tj ET";
    let pages = [page("0 0 200 100", text), page("0 0 100 100", SQUARE)];
    let whole = document(&pages, "");
    for end in (0..whole.len()).step_by(10) {
        read_all(whole[..end].to_vec());
    }
}
