use std::sync::atomic::Ordering;

use contract::{BookId, PageIndex, Place, SectionRole};
use gateway_pdf::{OutlineEntry, Spot};
use gateway_store::{LibraryStore, StoredSection, Unfilled};
use testkit::run;
use testkit::samples::scope;

use crate::shelf::{LOST, SOUND, Shelf, UNREADABLE, shelf};

/// Two pages of two lines each.
const FILE: &str = "one two\nthree\x0cfour five\nsix";

fn entry(title: &str, level: u8, page: u32, down: Option<f64>) -> OutlineEntry {
    let spot = down.map(|down| Spot::new(None, Some(down)).expect("a spot"));
    OutlineEntry::new(title.to_owned(), level, PageIndex::new(page), spot).expect("an entry")
}

/// A shelf whose files have a chapter on the second line of the first page, a
/// part of it on the second page and one line past the end.
fn outlined() -> Shelf {
    let shelf = shelf();
    *shelf.stage.outline.lock().expect("the outline") = vec![
        entry("Chapter 1", 0, 0, Some(0.09)),
        entry("Sand", 1, 1, None),
        entry("Nowhere", 1, 7, None),
    ];
    shelf
}

/// A book of which only the labels were looked for.
fn labelled_before(shelf: &Shelf) -> BookId {
    let book = shelf.saved_before(1, FILE);
    run(shelf.store.set_labels(&scope(1), book, &[None, None])).expect("the labels");
    book
}

fn sections(shelf: &Shelf, book: BookId) -> Vec<StoredSection> {
    run(shelf.store.sections(&scope(1), book)).expect("the sections")
}

fn waiting(shelf: &Shelf) -> Vec<Unfilled> {
    run(shelf.store.unfilled()).expect("the list")
}

fn of_the_file() -> Vec<StoredSection> {
    let at = |page, character| Place {
        page: PageIndex::new(page),
        character,
    };
    let made = |title: &str, level, role, start| StoredSection {
        title: title.to_owned(),
        level,
        role,
        start,
    };
    vec![
        made("Chapter 1", 0, SectionRole::Chapter, at(0, 8)),
        made("Sand", 1, SectionRole::Other, at(1, 0)),
    ]
}

#[test]
fn a_book_is_added_with_the_sections_of_its_file() {
    let shelf = outlined();

    let book = shelf.added(FILE);

    assert_eq!(sections(&shelf, book), of_the_file());
    assert_eq!(waiting(&shelf), []);
}

#[test]
fn entries_that_go_back_and_forth_between_pages_keep_their_own_starts() {
    let shelf = shelf();
    *shelf.stage.outline.lock().expect("the outline") = vec![
        entry("six", 0, 1, Some(0.09)),
        entry("three", 0, 0, Some(0.09)),
        entry("no height", 0, 1, None),
        entry("six again", 0, 1, Some(0.09)),
    ];

    let book = shelf.added(FILE);

    let starts: Vec<(u32, u32)> = sections(&shelf, book)
        .iter()
        .map(|section| (section.start.page.get(), section.start.character))
        .collect();
    assert_eq!(starts, [(1, 10), (0, 8), (1, 0), (1, 10)]);
}

#[test]
fn a_book_from_before_gets_its_sections_and_is_not_read_again() {
    let shelf = outlined();
    let book = labelled_before(&shelf);

    shelf.fill_once();

    assert_eq!(sections(&shelf, book), of_the_file());
}

#[test]
fn a_book_whose_outline_is_lost_is_added_and_waits() {
    let shelf = outlined();
    shelf.stage.state.store(LOST, Ordering::SeqCst);

    let book = shelf.added(FILE);

    assert_eq!(sections(&shelf, book), []);
    assert_eq!(waiting(&shelf).len(), 1);
    let failed = run(shelf.library.fill_old_books()).expect("tried");
    assert_eq!(failed.len(), 1);
    shelf.stage.state.store(SOUND, Ordering::SeqCst);
    run(shelf.library.fill_old_books()).expect("filled");
    assert_eq!(sections(&shelf, book), of_the_file());
}

#[test]
fn a_table_of_contents_that_cannot_be_read_is_none_and_looked_at() {
    let shelf = outlined();
    shelf.stage.state.store(UNREADABLE, Ordering::SeqCst);

    let book = shelf.added(FILE);

    let kept = (sections(&shelf, book), waiting(&shelf));
    assert_eq!(kept, (Vec::new(), Vec::new()));
}
