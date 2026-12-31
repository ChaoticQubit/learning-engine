use contract::PageIndex;
use gateway_pdf::{MOST_LETTERS, MOST_MARKS, PageMarks, PdfDocument, PdfError};
use pdf_process::{Limits, ProcessPdf};

use crate::marked::{heavy, two_of_each};
use crate::{LONG, child, open, reader, text};

fn marks(document: &dyn PdfDocument, page: u32) -> Result<PageMarks, PdfError> {
    document.marks(PageIndex::new(page))
}

/// What the document of a child that sends this header and body gives.
fn sent(header: &str, body: &[u8]) -> Result<PageMarks, PdfError> {
    let hex: String = body.iter().map(|byte| format!("{byte:02x}")).collect();
    let file = format!("sends:{header}|{hex}");
    let document = open(&reader(), &file).expect("a document");
    marks(document.as_ref(), 99)
}

fn header(width: &str, letters: usize, marks: usize) -> String {
    format!(
        r#"{{"Ok":{{"Read":{{"width":{width},"height":100.0,"letters":{letters},"marks":{marks}}}}}}}"#
    )
}

fn numbers(numbers: &[f32]) -> Vec<u8> {
    numbers
        .iter()
        .flat_map(|number| number.to_le_bytes())
        .collect()
}

/// A letter as sent: its length, its text and ten numbers.
fn letter(text: &[u8], ten: [f32; 10]) -> Vec<u8> {
    let length = u32::try_from(text.len()).expect("short");
    [&length.to_le_bytes(), text, &numbers(&ten)].concat()
}

const FRAME: [f32; 4] = [1.0, 2.0, 3.0, 4.0];
const LETTER: [f32; 10] = [1.0, 2.0, 3.0, 4.0, 9.0, 1.0, 3.5, 1.0, 0.0, 2.0];

fn mark(kind: u8, frame: [f32; 4]) -> Vec<u8> {
    [&[kind][..], &numbers(&frame)].concat()
}

#[test]
fn every_answer_for_the_marks_arrives_as_the_reader_gave_it() {
    let document = open(&reader(), "a").expect("a document");
    let read = PageMarks::Read(two_of_each().expect("a page"));

    assert_eq!(marks(document.as_ref(), 0), Ok(read));
    assert_eq!(marks(document.as_ref(), 2), Ok(PageMarks::TooMuch));
    assert_eq!(marks(document.as_ref(), 3), Ok(PageMarks::NotOffered));
    assert_eq!(marks(document.as_ref(), 4), Err(PdfError::Damaged));
    assert_eq!(text(document.as_ref(), 0), Ok("a".to_owned()));
}

#[test]
fn the_fullest_page_arrives_whole_and_small() {
    let limits = Limits {
        open: LONG,
        call: LONG,
        answer: 8 << 20,
    };
    let reader = ProcessPdf::new(child(), vec!["serve".into()], limits);
    let document = open(&reader, "a").expect("a document");
    let page = heavy().expect("a page");
    assert_eq!(page.letters().len(), MOST_LETTERS);
    assert_eq!(page.marks().len(), MOST_MARKS);

    assert_eq!(marks(document.as_ref(), 1), Ok(PageMarks::Read(page)));
}

#[test]
fn a_page_written_by_hand_arrives() {
    let body = [letter(b"a", LETTER), mark(2, FRAME)].concat();

    let Ok(PageMarks::Read(page)) = sent(&header("100.0", 1, 1), &body) else {
        panic!("not read");
    };
    assert_eq!((page.letters().len(), page.marks().len()), (1, 1));
}

#[test]
fn marks_no_reader_may_give_end_the_document() {
    let one = header("100.0", 1, 0);
    let drawn = header("100.0", 0, 1);
    let mut endless = LETTER;
    endless[9] = f32::INFINITY;
    let mut outside = LETTER;
    outside[2] = 101.0;
    let cases = [
        (one.clone(), letter(b"a", endless)),
        (one.clone(), letter(b"a", outside)),
        (one.clone(), letter(&[0xff], LETTER)),
        (one.clone(), letter(b"a", LETTER)[..20].to_vec()),
        (one.clone(), [letter(b"a", LETTER), vec![0]].concat()),
        (drawn.clone(), mark(3, FRAME)),
        (drawn.clone(), mark(0, [3.0, 2.0, 1.0, 4.0])),
        (drawn, mark(0, [1.0, f32::NAN, 3.0, 4.0])),
        (header("100.0", MOST_LETTERS + 1, 0), Vec::new()),
        (header("100.0", 0, MOST_MARKS + 1), Vec::new()),
        (header("1e39", 0, 1), mark(0, FRAME)),
        (one.clone(), letter(&[b'a'; 33], LETTER)),
    ];

    for (row, (header, body)) in cases.iter().enumerate() {
        assert_eq!(sent(header, body), Err(PdfError::Lost), "row {row}");
    }
}

#[test]
fn a_letter_of_thirty_two_wide_characters_arrives() {
    let text = "\u{1d538}".repeat(32);
    let body = letter(text.as_bytes(), LETTER);

    let Ok(PageMarks::Read(page)) = sent(&header("100.0", 1, 0), &body) else {
        panic!("not read");
    };
    assert_eq!(page.letters()[0].text, text);
}
