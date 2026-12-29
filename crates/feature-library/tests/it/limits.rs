use std::sync::Arc;

use feature_library::LibraryError;
use gateway_pdf::PdfError;
use testkit::run;
use testkit::samples::scope;

use crate::fake::{BAD_PAGE, add, library};

const LARGEST_FILE: usize = 500_000_000;

#[test]
fn refuses_a_file_over_500_megabytes() {
    let library = library();
    let over = library.read(Arc::from(vec![0; LARGEST_FILE + 1])).map(drop);
    assert_eq!(over, Err(LibraryError::FileTooLarge));
    let largest = library.read(Arc::from(vec![0; LARGEST_FILE])).map(drop);
    assert_eq!(largest, Err(LibraryError::Pdf(PdfError::Damaged)));
}

#[test]
fn refuses_a_blank_or_long_title() {
    let library = library();
    for blank in ["", " \n\t "] {
        assert_eq!(add(&library, 1, blank, "a"), Err(LibraryError::BlankTitle));
    }
    let long = "é".repeat(301);
    assert_eq!(
        add(&library, 1, &long, "a"),
        Err(LibraryError::TitleTooLong)
    );
    assert_eq!(run(library.books(&scope(1))).unwrap(), []);
    assert!(add(&library, 1, &"é".repeat(300), "a").is_ok());
}

#[test]
fn refuses_a_file_without_pages() {
    assert_eq!(add(&library(), 1, "Empty", ""), Err(LibraryError::NoPages));
}

#[test]
fn takes_5000_pages_and_no_more() {
    let library = library();
    let over = "\x0c".repeat(5000);
    assert_eq!(
        add(&library, 1, "Long", &over),
        Err(LibraryError::TooManyPages)
    );
    let added = add(&library, 1, "Long", &"\x0c".repeat(4999)).unwrap();
    assert_eq!((added.pages, added.has_text), (5000, false));
}

#[test]
fn a_page_that_cannot_be_read_does_not_cost_the_book() {
    let file = format!("one\x0c{BAD_PAGE}\x0cthree");
    let added = add(&library(), 1, "Scratched", &file).unwrap();
    assert_eq!((added.pages, added.has_text), (3, true));
    let added = add(&library(), 1, "Ruined", BAD_PAGE).unwrap();
    assert_eq!((added.pages, added.has_text), (1, false));
}
