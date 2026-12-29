use contract::{BookId, CharRange, PageIndex, Timestamp};
use feature_library::LibraryError;
use gateway_pdf::{LongestSide, PdfError};
use gateway_store::StoreError;
use testkit::run;
use testkit::samples::{id, scope};

use crate::fake::{add, library, library_that_fails_once};

#[test]
fn adds_lists_opens_and_reads_a_book() {
    let library = library();
    let added = add(&library, 1, "Cells", "a cell\x0chas a nucleus").unwrap();
    assert_eq!(added.book.title, "Cells");
    assert_eq!(added.book.added, Timestamp::from_millis(7));
    assert_eq!((added.pages, added.has_text), (2, true));
    assert_eq!(
        run(library.books(&scope(1))).unwrap(),
        std::slice::from_ref(&added.book)
    );
    let open = run(library.open(&scope(1), added.book.id)).unwrap();
    assert_eq!(open.page_count(), 2);
    let view = open.clone().page(PageIndex::new(1)).unwrap();
    assert_eq!(view.text, "has a nucleus");
    let ranges: Vec<CharRange> = view.words.iter().map(|word| word.range).collect();
    let expected =
        [(0, 3), (4, 5), (6, 13)].map(|(start, end)| CharRange::new(start, end).unwrap());
    assert_eq!(ranges, expected);
    let longest = LongestSide::new(100).unwrap();
    let picture = open.picture(PageIndex::new(1), longest).unwrap();
    assert_eq!(picture.pixels(), [1; 4]);
}

#[test]
fn refuses_a_page_the_book_does_not_have() {
    let library = library();
    let added = add(&library, 1, "Cells", "a cell").unwrap();
    let open = run(library.open(&scope(1), added.book.id)).unwrap();
    let page = PageIndex::new(1);
    let missing = LibraryError::Pdf(PdfError::NoSuchPage { page, count: 1 });
    assert_eq!(open.page(page), Err(missing));
}

#[test]
fn gives_the_saved_book_for_the_same_file() {
    let library = library();
    let first = add(&library, 1, "Cells", "a cell").unwrap();
    let again = add(&library, 1, "Another title", "a cell").unwrap();
    assert_eq!(again, first);
    assert_eq!(run(library.books(&scope(1))).unwrap(), [first.book]);
}

#[test]
fn keeps_each_book_from_another_learner() {
    let library = library();
    let mine = add(&library, 1, "Cells", "a cell").unwrap().book;
    assert_eq!(run(library.books(&scope(2))).unwrap(), []);
    let refused = run(library.open(&scope(2), mine.id)).map(drop);
    assert_eq!(refused, Err(LibraryError::Store(StoreError::NotFound)));
    let theirs = add(&library, 2, "Cells", "a cell").unwrap().book;
    assert_ne!(theirs.id, mine.id);
}

#[test]
fn refuses_a_book_that_is_not_there() {
    let unknown: BookId = id(9);
    let refused = run(library().open(&scope(1), unknown)).map(drop);
    assert_eq!(refused, Err(LibraryError::Store(StoreError::NotFound)));
}

#[test]
fn repairs_a_failed_add_by_adding_again() {
    let library = library_that_fails_once();
    let failed = add(&library, 1, "Cells", "a cell");
    let why = StoreError::Unavailable("made up".to_owned());
    assert_eq!(failed, Err(LibraryError::Store(why)));
    assert_eq!(run(library.books(&scope(1))).unwrap(), []);
    let added = add(&library, 1, "Cells", "a cell").unwrap();
    assert!(run(library.open(&scope(1), added.book.id)).is_ok());
}

#[test]
fn says_whether_a_book_has_words_to_pick() {
    for (file, has_text) in [(" \x0c\x0c \n ", false), ("\x0c\x0clast", true)] {
        let library = library();
        let added = add(&library, 1, "Scans", file).unwrap();
        assert_eq!((added.pages, added.has_text), (3, has_text));
    }
}
