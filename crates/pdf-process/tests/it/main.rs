mod labels;
mod lifetime;
mod outline;

use std::path::PathBuf;
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use contract::{CharRange, LongestSide, PageIndex, Rect};
use gateway_pdf::{PdfDocument, PdfError, PdfReader};
use pdf_process::{Limits, ProcessPdf};

/// Room for a busy computer; only the faults that must end use `SHORT`.
const LONG: Duration = Duration::from_secs(30);
const SHORT: Duration = Duration::from_secs(2);
const ANSWER: usize = 4096;

fn child() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_pdf-process-child"))
}

fn started_with(word: &str, open: Duration, call: Duration) -> ProcessPdf {
    let limits = Limits {
        open,
        call,
        answer: ANSWER,
    };
    ProcessPdf::new(child(), vec![word.into()], limits)
}

fn reader() -> ProcessPdf {
    started_with("serve", LONG, LONG)
}

fn open(reader: &ProcessPdf, file: &str) -> Result<Box<dyn PdfDocument>, PdfError> {
    reader.open(Arc::from(file.as_bytes()))
}

fn text(document: &dyn PdfDocument, page: u32) -> Result<String, PdfError> {
    let words = document.words(PageIndex::new(page))?;
    Ok(words.text().to_owned())
}

fn side(side: u32) -> LongestSide {
    LongestSide::new(side).expect("a side")
}

#[test]
fn a_page_arrives_as_the_reader_gave_it() {
    let document = open(&reader(), "né 漢").expect("a document");

    assert_eq!(document.page_count(), 100);
    let words = document.words(PageIndex::new(0)).expect("words");
    assert_eq!(words.text(), "né 漢");
    let word = words.words().first().expect("a word");
    assert_eq!(Ok(word.range), CharRange::new(0, 4));
    assert_eq!(Ok(word.place), Rect::new(0.1, 0.2, 0.3, 0.4));
    let picture = document.picture(PageIndex::new(0), side(3)).expect("drawn");
    assert_eq!((picture.width(), picture.height()), (3, 1));
    assert_eq!(picture.pixels(), (0..12).collect::<Vec<u8>>());
}

#[test]
fn an_error_of_the_reader_arrives_as_it_was() {
    let reader = reader();
    assert_eq!(open(&reader, "locked").err(), Some(PdfError::Locked));
    assert_eq!(open(&reader, "damaged").err(), Some(PdfError::Damaged));
    let document = open(&reader, "a").expect("a document");
    let missing = PdfError::NoSuchPage {
        page: PageIndex::new(50),
        count: 100,
    };
    let cases = [
        (8, PdfError::PageTooLarge),
        (9, PdfError::Damaged),
        (10, PdfError::Locked),
        (11, PdfError::Failed),
        (13, PdfError::Lost),
        (50, missing),
    ];

    for (page, error) in cases {
        assert_eq!(text(document.as_ref(), page), Err(error), "page {page}");
    }
    assert_eq!(text(document.as_ref(), 0), Ok("a".to_owned()));
}

/// The fault is an error, the document gives nothing more, a new one does.
fn ends_the_document(reader: &ProcessPdf, page: u32) {
    let document = open(reader, "a").expect("a document");

    assert_eq!(text(document.as_ref(), page), Err(PdfError::Lost));
    assert_eq!(text(document.as_ref(), 0), Err(PdfError::Lost));
    let again = open(reader, "b").expect("a new document");
    assert_eq!(text(again.as_ref(), 0), Ok("b".to_owned()));
}

#[test]
fn an_end_before_or_inside_an_answer_is_an_error() {
    let reader = reader();
    for page in [2, 3] {
        ends_the_document(&reader, page);
    }
}

#[test]
fn an_answer_that_claims_too_much_or_makes_no_sense_is_an_error() {
    let reader = reader();
    for page in [4, 5] {
        ends_the_document(&reader, page);
    }
}

#[test]
fn an_answer_over_the_limit_is_an_error() {
    let document = open(&reader(), "a").expect("a document");
    let most = u32::try_from(ANSWER / 4).expect("a number");

    assert!(document.picture(PageIndex::new(0), side(most)).is_ok());
    let longer = document.picture(PageIndex::new(0), side(most + 1));
    assert_eq!(longer.err(), Some(PdfError::Lost));
    assert_eq!(text(document.as_ref(), 0), Err(PdfError::Lost));
}

#[test]
fn a_call_that_hangs_is_an_error_after_its_limit() {
    let reader = started_with("serve", LONG, SHORT);
    let started = Instant::now();

    ends_the_document(&reader, 1);
    assert!(started.elapsed() >= SHORT);
    assert!(started.elapsed() < LONG, "{:?}", started.elapsed());
}

#[test]
fn an_open_that_hangs_is_an_error_after_its_limit() {
    let reader = started_with("serve", SHORT, LONG);
    let started = Instant::now();

    assert_eq!(open(&reader, "hang").err(), Some(PdfError::Lost));
    assert!(started.elapsed() < LONG, "{:?}", started.elapsed());
    assert!(open(&reader, "a").is_ok());
}

#[test]
fn a_program_that_takes_no_input_is_an_error_after_the_limit() {
    let reader = started_with("deaf", SHORT, LONG);
    let started = Instant::now();
    let file: Arc<[u8]> = vec![0; 4 << 20].into();

    assert_eq!(reader.open(file).err(), Some(PdfError::Lost));
    assert!(started.elapsed() < LONG, "{:?}", started.elapsed());
}

#[test]
fn a_program_that_ends_at_once_or_is_not_there_is_an_error() {
    let ends = started_with("no such word", LONG, LONG);
    let limits = Limits {
        open: LONG,
        call: LONG,
        answer: ANSWER,
    };
    let absent = ProcessPdf::new(PathBuf::from("no/such/program"), Vec::new(), limits);

    for reader in [ends, absent] {
        assert_eq!(open(&reader, "a").err(), Some(PdfError::Lost));
    }
}

#[test]
fn no_call_waits_past_the_end_given_at_the_open() {
    let started = Instant::now();
    let file = Arc::from(&b"a"[..]);

    let document = reader().open_until(file, started + SHORT).expect("opened");

    assert_eq!(text(document.as_ref(), 1), Err(PdfError::Lost));
    assert!(started.elapsed() < LONG, "{:?}", started.elapsed());
}

#[test]
fn an_open_does_not_wait_past_its_end() {
    let end = Instant::now() + SHORT;

    let opened = reader().open_until(Arc::from(&b"hang"[..]), end);

    assert_eq!(opened.err(), Some(PdfError::Lost));
    assert!(end.elapsed() < LONG - SHORT, "{:?}", end.elapsed());
}

#[test]
fn much_error_output_does_not_block_the_answer() {
    let document = open(&reader(), "a").expect("a document");

    assert_eq!(text(document.as_ref(), 6), Ok("a".to_owned()));
}

#[cfg(unix)]
#[test]
fn ctrl_c_in_a_terminal_does_not_reach_the_process() {
    let document = open(&reader(), "a").expect("a document");

    assert_eq!(text(document.as_ref(), 12), Ok("leads".to_owned()));
}

#[test]
fn documents_open_at_once_do_not_mix() {
    let reader = reader();
    let read = |name: &str| {
        let document = open(&reader, name).expect("a document");
        for _ in 0..50 {
            assert_eq!(text(document.as_ref(), 0), Ok(name.to_owned()));
        }
    };

    thread::scope(|scope| {
        for name in ["first", "second", "third", "fourth"] {
            scope.spawn(move || read(name));
        }
    });
}
