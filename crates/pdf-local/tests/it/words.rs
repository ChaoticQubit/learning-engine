use contract::{LongestSide, Rect};
use gateway_pdf::{PageWords, PdfDocument};

use crate::marks::read;
use crate::pdf_file::{FIRST, Page, document, document_with, open, opened, page, stream};

const WIDE: &str = "0 0 200 100";

fn words(shown: &dyn PdfDocument) -> PageWords {
    shown.words(FIRST).expect("the words of the page")
}

fn listed(found: &PageWords) -> Vec<&str> {
    let all = found.words().iter();
    all.map(|word| found.word_text(word).expect("its own word"))
        .collect()
}

fn text_of(content: &str) -> String {
    words(opened(page(WIDE, content)).as_ref())
        .text()
        .to_owned()
}

/// Each case is what one line of the page shows, and the text read from it.
pub(crate) fn reads(cases: &[(&str, &str)]) {
    for (shown, text) in cases {
        let content = format!("BT /F1 12 Tf 20 60 Td {shown} ET");
        assert_eq!(text_of(&content), *text, "{shown}");
    }
}

#[test]
fn words_follow_each_other_and_lines_are_broken() {
    let content = "BT /F1 12 Tf 20 70 Td (Hello world) Tj 0 -20 Td (second  line) Tj ET";
    let found = words(opened(page(WIDE, content)).as_ref());
    assert_eq!(found.text(), "Hello world\nsecond line");
    assert_eq!(listed(&found), ["Hello", "world", "second", "line"]);
}

#[test]
fn a_gap_parts_words_and_a_kern_does_not() {
    let cases = [
        ("[(one) -500 (two)] TJ", "one two"),
        ("[(one) -60 (two)] TJ", "onetwo"),
        ("(one) Tj 60 0 Td (two) Tj", "one two"),
        (
            "(one) Tj 100 0 Td (two) Tj -100 -30 Td (end) Tj",
            "one two\nend",
        ),
    ];
    reads(&cases);
}

#[test]
fn a_raised_number_is_written_with_a_caret() {
    let cases = [
        ("(10) Tj /F1 8 Tf 4 Ts (-34) Tj", "10^-34"),
        (
            "(s) Tj /F1 8 Tf 4 Ts (-1) Tj /F1 12 Tf 0 Ts (, then) Tj",
            "s^-1, then",
        ),
        ("(1) Tj /F1 8 Tf 4 Ts (st) Tj", "1st"),
        ("(H) Tj /F1 8 Tf -2 Ts (2) Tj /F1 12 Tf 0 Ts (O) Tj", "H2O"),
    ];
    reads(&cases);
}

#[test]
fn text_outside_the_crop_box_is_gone() {
    let content = "BT /F1 12 Tf 20 60 Td (kept) Tj 150 0 Td (gone) Tj ET \
                   BT /F1 12 Tf 85 30 Td (halved) Tj ET";
    let shown = opened(Page {
        more: "/CropBox [0 0 100 100]",
        ..page(WIDE, content)
    });
    let found = words(shown.as_ref());
    assert_eq!(found.text(), "kept\nhalved");
    assert_eq!(found.words()[1].place.right(), 1.0);
}

/// The box of the dark pixels around `place`, in pixels of the picture.
fn ink(shown: &dyn PdfDocument, place: Rect) -> ([f64; 4], [f64; 4]) {
    let side = LongestSide::new(1_600).expect("a side in range");
    let picture = shown.picture(FIRST, side).expect("a picture");
    let (width, height) = (f64::from(picture.width()), f64::from(picture.height()));
    let expected = [
        place.left() * width,
        place.top() * height,
        place.right() * width,
        place.bottom() * height,
    ];
    let mut found = [width, height, 0.0, 0.0];
    for (at, pixel) in picture.pixels().as_chunks::<4>().0.iter().enumerate() {
        let x = (at % picture.width() as usize) as f64;
        let y = (at / picture.width() as usize) as f64;
        let near = x >= expected[0] - 8.0
            && x <= expected[2] + 8.0
            && y >= expected[1] - 8.0
            && y <= expected[3] + 8.0;
        if near && pixel[0] < 140 {
            found = [
                found[0].min(x),
                found[1].min(y),
                found[2].max(x + 1.0),
                found[3].max(y + 1.0),
            ];
        }
    }
    (expected, found)
}

#[test]
fn the_box_of_a_word_lies_on_its_ink() {
    let content = "BT /F1 14 Tf 30 70 Td (Typography) Tj 0 -40 Td (jumps) Tj ET";
    let turns = [
        "",
        "/Rotate 90",
        "/Rotate 180",
        "/Rotate 270",
        "/CropBox [20 10 180 95]",
    ];
    for more in turns {
        let shown = opened(Page {
            more,
            ..page(WIDE, content)
        });
        let found = words(shown.as_ref());
        assert_eq!(listed(&found), ["Typography", "jumps"], "{more}");
        for word in found.words() {
            let (expected, inked) = ink(shown.as_ref(), word.place);
            let off = expected.iter().zip(inked).map(|(a, b)| (a - b).abs());
            assert!(
                off.fold(0.0, f64::max) <= 1.5,
                "{more} {expected:?} {inked:?}"
            );
        }
    }
}

/// A map from character codes to text, as `pairs` of hex strings.
fn unicode_map(pairs: &str, count: usize) -> String {
    stream(&format!(
        "/CIDInit /ProcSet findresource begin 12 dict begin begincmap\n\
         1 begincodespacerange <00> <FF> endcodespacerange\n\
         {count} beginbfchar {pairs} endbfchar\n\
         endcmap CMapName currentdict /CMap defineresource pop end end"
    ))
}

fn read_in_font(objects: &[String], shown: &str) -> String {
    let content = format!("BT /F2 12 Tf 20 60 Td {shown} Tj ET");
    let sample = Page {
        fonts: "/F2 4 0 R",
        ..page(WIDE, content)
    };
    let bytes = document_with(&[sample], "", objects);
    let shown = open(bytes).expect("the sample opens");
    words(shown.as_ref()).text().to_owned()
}

#[test]
fn joined_letters_are_written_out_and_unreadable_ones_dropped() {
    let font = "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica \
                /Encoding /WinAnsiEncoding /ToUnicode 5 0 R >>";
    let pairs = "<41> <FB01> <42> <FB04> <43> <FFFD> <44> <0007>";
    let objects = [font.to_owned(), unicode_map(pairs, 4)];
    assert_eq!(read_in_font(&objects, "(AxBCDy)"), "fixffly");
}

#[test]
fn the_text_of_one_letter_ends_after_thirty_two_characters() {
    let font = "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica \
                /Encoding /WinAnsiEncoding /ToUnicode 5 0 R >>";
    let pairs = format!("<41> <{}>", "007A".repeat(100));
    let objects = [font.to_owned(), unicode_map(&pairs, 1)];
    let content = "BT /F2 12 Tf 20 60 Td (A) Tj ET";
    let sample = Page {
        fonts: "/F2 4 0 R",
        ..page(WIDE, content)
    };
    let bytes = document_with(&[sample], "", &objects);
    let cut = "z".repeat(32);

    assert_eq!(read_in_font(&objects, "(A)"), cut);
    assert_eq!(read(bytes).letters()[0].text, cut);
}

#[test]
fn a_type_3_letter_without_text_is_read_by_its_code() {
    let widths = "600 ".repeat(77);
    let font = format!(
        "<< /Type /Font /Subtype /Type3 /FontBBox [0 0 1000 1000] \
         /FontMatrix [0.001 0 0 0.001 0 0] /CharProcs << /box 5 0 R >> \
         /Encoding << /Differences [1 /box 77 /box] >> /FirstChar 1 /LastChar 77 \
         /Widths [{widths}] /Resources << >> /ToUnicode 6 0 R >>"
    );
    let objects = [
        font,
        stream("600 0 d0 100 0 400 700 re f"),
        unicode_map("<01> <00000000> <4D> <00000000>", 2),
    ];
    assert_eq!(read_in_font(&objects, "<4D014D>"), "MM");
}

#[test]
fn an_empty_page_has_no_words() {
    let found = words(opened(page(WIDE, "")).as_ref());
    assert_eq!((found.text(), found.words().len()), ("", 0));
}

#[test]
fn pages_can_be_read_from_many_threads() {
    let pages: Vec<Page> = (0..8)
        .map(|at| page(WIDE, format!("BT /F1 12 Tf 20 60 Td (page {at}) Tj ET")))
        .collect();
    let shown = open(document(&pages, "")).expect("the sample opens");
    let shown = shown.as_ref();
    std::thread::scope(|threads| {
        for index in (0..8).chain(0..8) {
            threads.spawn(move || {
                let found = shown.words(contract::PageIndex::new(index)).expect("words");
                assert_eq!(found.text(), format!("page {index}"));
            });
        }
    });
}
