//! Pages with more on them than is read, and forms that do not end.

use gateway_pdf::{MOST_LETTERS, MOST_MARKS, PageMarks};

use crate::marks::{WIDE, answer, form, read, with_objects};
use crate::pdf_file::{FIRST, document, open, page};

fn repeated(content: &str, times: usize) -> Vec<u8> {
    document(&[page(WIDE, content.repeat(times))], "")
}

fn letters(count: usize) -> Vec<u8> {
    let line = format!("BT /F1 1 Tf 0 50 Td ({}) Tj ET", "a".repeat(count));
    document(&[page(WIDE, line)], "")
}

/// A page that draws the form `A`, which has no resources of its own and so
/// finds itself in those of the page and draws itself `times` over.
fn holding_itself(times: usize) -> Vec<u8> {
    let content = format!("0 0 10 10 re f {}", "/A Do ".repeat(times));
    let length = content.len();
    let form = format!(
        "<< /Type /XObject /Subtype /Form /BBox [{WIDE}] /Length {length} >>\n\
         stream\n{content}\nendstream"
    );
    with_objects("/XObject << /A 5 0 R >>", "/A Do", &[form])
}

#[test]
fn a_page_is_read_up_to_the_most_marks() {
    let mark = "0 0 1 1 re f ";

    assert_eq!(read(repeated(mark, MOST_MARKS)).marks().len(), MOST_MARKS);
    assert_eq!(answer(repeated(mark, MOST_MARKS + 1)), PageMarks::TooMuch);
}

#[test]
fn a_page_is_read_up_to_the_most_letters_and_its_text_is_read_past_them() {
    assert!(matches!(answer(letters(MOST_LETTERS)), PageMarks::Read(_)));
    let shown = open(letters(MOST_LETTERS + 1)).expect("the sample opens");

    assert_eq!(shown.marks(FIRST), Ok(PageMarks::TooMuch));
    let words = shown.words(FIRST).expect("the words");
    assert!(words.text().len() > 100);
}

#[test]
fn work_that_leaves_no_mark_is_limited_too() {
    assert_eq!(
        answer(repeated("300 0 1 1 re f ", 600_000)),
        PageMarks::TooMuch
    );
}

#[test]
fn a_form_that_holds_itself_ends() {
    let marked = read(holding_itself(1));

    assert!((2..=64).contains(&marked.marks().len()), "{marked:?}");
}

#[test]
fn a_form_that_names_itself_is_drawn_once() {
    let itself = "/XObject << /A 5 0 R >>";
    let named = form(itself, "", "0 0 10 10 re f /A Do");
    let marked = read(with_objects(itself, "/A Do", &[named]));

    assert_eq!(marked.marks().len(), 1);
}

#[test]
fn a_form_that_holds_itself_twice_is_too_much() {
    assert_eq!(answer(holding_itself(2)), PageMarks::TooMuch);
}

#[test]
fn a_picture_that_claims_too_many_pixels_is_too_much_and_the_document_answers_on() {
    let image = "<< /Type /XObject /Subtype /Image /Width 40000 /Height 40000 \
                 /BitsPerComponent 1 /ColorSpace /DeviceGray /Length 1 >>\nstream\nA\nendstream";
    let bytes = with_objects("/XObject << /I 5 0 R >>", "/I Do", &[image.to_owned()]);
    let shown = open(bytes).expect("the sample opens");

    assert_eq!(shown.marks(FIRST), Ok(PageMarks::TooMuch));
    assert_eq!(shown.words(FIRST).expect("the words").text(), "");
}
