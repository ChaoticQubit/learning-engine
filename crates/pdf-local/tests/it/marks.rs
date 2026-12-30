//! What stands on a page: where the learner sees it, on PDFs written by hand.

use gateway_pdf::{Frame, MarkKind, Marked, PageMarks};
use testkit::pdf::file;

use crate::pdf_file::{FIRST, Page, document, open, opened, page, stream};

pub(crate) const WIDE: &str = "0 0 200 100";

pub(crate) type Seen = (MarkKind, [i32; 4]);

/// One page of `WIDE` with these resources, with `objects` numbered from 5.
pub(crate) fn with_objects(resources: &str, content: &str, objects: &[String]) -> Vec<u8> {
    let mut all = vec![
        "<< /Type /Catalog /Pages 2 0 R >>".to_owned(),
        "<< /Type /Pages /Kids [3 0 R] /Count 1 >>".to_owned(),
        format!(
            "<< /Type /Page /Parent 2 0 R /MediaBox [{WIDE}] /Contents 4 0 R \
             /Resources << {resources} >> >>"
        ),
        stream(content),
    ];
    all.extend_from_slice(objects);
    file(&all, "")
}

/// A form over the whole page that draws `content`.
pub(crate) fn form(resources: &str, more: &str, content: &str) -> String {
    let length = content.len();
    format!(
        "<< /Type /XObject /Subtype /Form /BBox [{WIDE}] {more} /Resources << {resources} >> \
         /Length {length} >>\nstream\n{content}\nendstream"
    )
}

pub(crate) fn answer(bytes: Vec<u8>) -> PageMarks {
    let shown = open(bytes).expect("the sample opens");
    shown.marks(FIRST).expect("an answer")
}

pub(crate) fn read(bytes: Vec<u8>) -> Marked {
    match answer(bytes) {
        PageMarks::Read(marked) => marked,
        other => panic!("not read: {other:?}"),
    }
}

fn of(page: Page) -> Marked {
    read(document(&[page], ""))
}

fn sides(frame: Frame) -> [i32; 4] {
    [frame.left(), frame.top(), frame.right(), frame.bottom()].map(|side| side.round() as i32)
}

pub(crate) fn seen(marked: &Marked) -> Vec<Seen> {
    let marks = marked.marks().iter();
    marks.map(|mark| (mark.kind, sides(mark.frame))).collect()
}

fn drawn(content: &str) -> Vec<Seen> {
    seen(&of(page(WIDE, content)))
}

#[test]
fn a_line_and_a_filled_box_are_marks() {
    let content = "10 20 m 90 20 l S 0.5 g 20 30 40 10 re f 100 10 20 20 re B";

    assert_eq!(
        drawn(content),
        [
            (MarkKind::Stroke, [10, 80, 90, 80]),
            (MarkKind::Fill, [20, 60, 60, 70]),
            (MarkKind::Fill, [100, 70, 120, 90]),
            (MarkKind::Stroke, [100, 70, 120, 90]),
        ]
    );
}

#[test]
fn a_fill_that_cannot_be_seen_and_a_path_that_is_not_painted_are_no_marks() {
    assert_eq!(drawn("1 g 20 30 40 10 re f 10 10 5 5 re n"), []);
}

#[test]
fn a_picture_stands_where_its_transform_puts_it_and_is_not_unpacked() {
    let image = "<< /Type /XObject /Subtype /Image /Width 4000 /Height 2000 /BitsPerComponent 8 \
                 /ColorSpace /DeviceRGB /Filter /DCTDecode /Length 1 >>\nstream\nA\nendstream";
    let content = "q 50 0 0 20 30 40 cm /I Do Q";
    let marked = read(with_objects(
        "/XObject << /I 5 0 R >>",
        content,
        &[image.to_owned()],
    ));

    assert_eq!(seen(&marked), [(MarkKind::Picture, [30, 40, 80, 60])]);
}

#[test]
fn a_picture_written_into_the_page_is_a_mark() {
    let content = "q 50 0 0 20 30 40 cm BI /W 1 /H 1 /BPC 8 /CS /G ID A EI Q";

    assert_eq!(drawn(content), [(MarkKind::Picture, [30, 40, 80, 60])]);
}

#[test]
fn letters_have_their_text_frame_size_and_line() {
    let marked = of(page(WIDE, "BT /F1 10 Tf 20 50 Td (A b) Tj ET"));
    let letters = marked.letters();

    let texts: Vec<&str> = letters.iter().map(|letter| letter.text.as_str()).collect();
    assert_eq!(texts, ["A", " ", "b"]);
    let first = &letters[0];
    assert_eq!(first.size, 10.0);
    assert_eq!(first.baseline.start, (20.0, 50.0));
    assert_eq!(first.baseline.along, (1.0, 0.0));
    assert!((first.baseline.advance - 6.67).abs() < 0.01);
    let [left, top, right, bottom] = sides(first.frame);
    assert!(left == 20 && right > 25 && (42..44).contains(&top) && bottom == 50);
}

#[test]
fn a_turned_page_is_read_as_it_is_shown() {
    let marked = of(Page {
        more: "/Rotate 90",
        ..page(WIDE, "0 0 40 10 re f BT /F1 10 Tf 20 50 Td (A) Tj ET")
    });

    assert_eq!((marked.size().width, marked.size().height), (100.0, 200.0));
    assert_eq!(seen(&marked), [(MarkKind::Fill, [0, 0, 10, 40])]);
    let letter = &marked.letters()[0];
    assert_eq!(letter.baseline.start, (50.0, 20.0));
    assert_eq!(letter.baseline.along, (0.0, 1.0));
}

#[test]
fn a_cropped_page_and_one_not_starting_at_zero_are_read_from_their_top_left() {
    let cropped = of(Page {
        more: "/CropBox [60 10 160 90]",
        ..page(WIDE, "70 20 30 10 re f")
    });
    let moved = of(page(
        "100 200 300 300",
        "110 220 40 10 re f BT /F1 10 Tf 120 250 Td (A) Tj ET",
    ));

    assert_eq!((cropped.size().width, cropped.size().height), (100.0, 80.0));
    assert_eq!(seen(&cropped), [(MarkKind::Fill, [10, 60, 40, 70])]);
    assert_eq!(seen(&moved), [(MarkKind::Fill, [10, 70, 50, 80])]);
    assert_eq!(moved.letters()[0].baseline.start, (20.0, 50.0));
}

#[test]
fn a_form_in_a_form_is_read_where_both_put_it() {
    let inner = form("", "/Matrix [1 0 0 1 5 0]", "0 0 10 10 re f");
    let outer = form(
        "/XObject << /B 6 0 R >>",
        "/Matrix [1 0 0 1 20 10]",
        "/B Do",
    );
    let bytes = with_objects("/XObject << /A 5 0 R >>", "/A Do", &[outer, inner]);

    assert_eq!(seen(&read(bytes)), [(MarkKind::Fill, [25, 80, 35, 90])]);
}

#[test]
fn a_clip_cuts_a_mark_and_hides_what_is_outside_it() {
    let cases = [
        (
            "10 10 50 50 re W n 0 0 200 100 re f",
            vec![[10, 40, 60, 90]],
        ),
        ("0 0 10 10 re W n 100 50 20 20 re f", vec![]),
        (
            "0 0 10 10 re W n 50 0 10 10 re W n 0 0 200 100 re f",
            vec![],
        ),
        (
            "q 0 0 10 10 re W n Q 100 50 20 20 re f",
            vec![[100, 30, 120, 50]],
        ),
    ];
    for (content, frames) in cases {
        let found: Vec<[i32; 4]> = drawn(content).into_iter().map(|mark| mark.1).collect();
        assert_eq!(found, frames, "{content}");
    }
}

#[test]
fn a_clip_cuts_a_letter_and_hides_one_outside_it() {
    let text = "BT /F1 10 Tf 20 50 Td (A) Tj ET";
    let cases = [
        (format!("0 0 10 10 re W n {text}"), vec![]),
        (format!("0 0 23 100 re W n {text}"), vec![(20, 23)]),
        (format!("q 0 0 10 10 re W n Q {text}"), vec![(20, 27)]),
        (
            format!("q 0 0 10 10 re W n {text} Q {text}"),
            vec![(20, 27)],
        ),
    ];
    for (content, across) in cases {
        let marked = of(page(WIDE, &content));
        let frames = marked.letters().iter().map(|letter| sides(letter.frame));
        let found: Vec<(i32, i32)> = frames.map(|[left, _, right, _]| (left, right)).collect();
        assert_eq!(found, across, "{content}");
    }
}

#[test]
fn what_is_outside_the_page_is_left_out_and_what_crosses_its_edge_is_cut() {
    let content = "300 10 10 10 re f -20 90 40 40 re f BT /F1 10 Tf 500 50 Td (A) Tj ET";
    let marked = of(page(WIDE, content));

    assert_eq!(seen(&marked), [(MarkKind::Fill, [0, 0, 20, 10])]);
    assert!(marked.letters().is_empty());
}

#[test]
fn a_page_without_anything_has_neither_letters_nor_marks() {
    let marked = of(page(WIDE, ""));

    assert_eq!((marked.size().width, marked.size().height), (200.0, 100.0));
    assert!(marked.letters().is_empty() && marked.marks().is_empty());
}

#[test]
fn a_page_that_is_not_there_is_named() {
    let shown = opened(page(WIDE, ""));
    let beyond = contract::PageIndex::new(1);

    assert_eq!(
        shown.marks(beyond),
        Err(gateway_pdf::PdfError::NoSuchPage {
            page: beyond,
            count: 1
        })
    );
}
