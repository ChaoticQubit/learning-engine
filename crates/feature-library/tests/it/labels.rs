use std::sync::atomic::Ordering;

use contract::BookId;
use gateway_store::LibraryStore;
use testkit::run;
use testkit::samples::{self, scope};

use crate::shelf::{LOST, SOUND, Shelf, shelf};

const FILE: &str = "one\x0ctwo";

fn labels(shelf: &Shelf, book: BookId) -> Vec<Option<String>> {
    run(shelf.library.labels(&scope(1), book)).expect("the labels")
}

fn waiting(shelf: &Shelf) -> usize {
    let waiting = run(shelf.store.unfilled()).expect("the list");
    waiting.iter().filter(|waiting| waiting.labels).count()
}

#[test]
fn a_book_is_added_with_the_labels_of_its_file() {
    let shelf = shelf();

    let book = shelf.added(FILE);

    assert_eq!(labels(&shelf, book), [Some("ii".to_owned()), None]);
    assert_eq!(waiting(&shelf), 0);
}

#[test]
fn a_book_from_before_gets_its_labels_and_is_not_read_again() {
    let shelf = shelf();
    let book = shelf.saved_before(1, FILE);

    shelf.fill_once();

    assert_eq!(labels(&shelf, book), [Some("ii".to_owned()), None]);
}

#[test]
fn a_book_whose_document_is_lost_waits_for_the_next_start() {
    let shelf = shelf();
    let book = shelf.saved_before(1, FILE);
    shelf.stage.state.store(LOST, Ordering::SeqCst);

    let failed = run(shelf.library.fill_old_books()).expect("tried");

    assert_eq!(failed.len(), 1);
    assert_eq!(waiting(&shelf), 1);
    shelf.stage.state.store(SOUND, Ordering::SeqCst);
    run(shelf.library.fill_old_books()).expect("labelled");
    assert_eq!(labels(&shelf, book), [Some("ii".to_owned()), None]);
}

#[test]
fn a_book_is_added_even_when_its_labels_cannot_be_read() {
    let shelf = shelf();
    shelf.stage.state.store(LOST, Ordering::SeqCst);

    let book = shelf.added(FILE);

    assert_eq!(labels(&shelf, book), [None, None]);
    assert_eq!(waiting(&shelf), 1);
}

#[test]
fn a_book_that_cannot_be_opened_does_not_stop_the_others() {
    let shelf = shelf();
    let without_a_file = samples::book(2);
    run(shelf.store.add_book(&scope(1), &without_a_file, &[], &[])).expect("the book");
    let book = shelf.saved_before(1, FILE);

    let failed = run(shelf.library.fill_old_books()).expect("tried");

    assert_eq!(failed.len(), 1);
    assert_eq!(labels(&shelf, book), [Some("ii".to_owned()), None]);
}
