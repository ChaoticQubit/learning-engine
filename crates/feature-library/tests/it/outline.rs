use std::sync::Arc;
use std::sync::atomic::{AtomicU8, AtomicU32, Ordering};

use contract::{BookId, LongestSide, PageIndex, Picture, Place, SectionRole};
use feature_library::Library;
use gateway_pdf::{Outline, OutlineEntry, PageWords, PdfDocument, PdfError, PdfReader, Spot};
use gateway_store::{LibraryStore, StoredSection, Unfilled};
use testkit::samples::{self, scope};
use testkit::{MemoryStore, run};

use crate::fake::{Reader, add};

/// Two pages of two lines each.
const FILE: &str = "one two\nthree\x0cfour five\nsix";

const SOUND: u8 = 0;
const LOST: u8 = 1;
const UNREADABLE: u8 = 2;

/// A file whose table of contents has a chapter on the second line of the
/// first page, a part of it on the second page and one line past the end.
#[derive(Default)]
struct Outlined {
    opened: Arc<AtomicU32>,
    state: Arc<AtomicU8>,
}

struct Document {
    pages: Box<dyn PdfDocument>,
    state: Arc<AtomicU8>,
}

impl PdfReader for Outlined {
    fn open(&self, pdf: Arc<[u8]>) -> Result<Box<dyn PdfDocument>, PdfError> {
        self.opened.fetch_add(1, Ordering::SeqCst);
        let pages = Reader.open(pdf)?;
        let state = Arc::clone(&self.state);
        Ok(Box::new(Document { pages, state }))
    }
}

fn entry(title: &str, level: u8, page: u32, down: Option<f64>) -> OutlineEntry {
    let spot = down.map(|down| Spot::new(None, Some(down)).expect("a spot"));
    OutlineEntry::new(title.to_owned(), level, PageIndex::new(page), spot).expect("an entry")
}

impl PdfDocument for Document {
    fn page_count(&self) -> u32 {
        self.pages.page_count()
    }

    fn outline(&self) -> Result<Outline, PdfError> {
        match self.state.load(Ordering::SeqCst) {
            LOST => Err(PdfError::Lost),
            UNREADABLE => Err(PdfError::Failed),
            _ => Ok(Outline::new(vec![
                entry("Chapter 1", 0, 0, Some(0.09)),
                entry("Sand", 1, 1, None),
                entry("Nowhere", 1, 7, None),
            ])
            .expect("an outline")),
        }
    }

    fn words(&self, page: PageIndex) -> Result<PageWords, PdfError> {
        self.pages.words(page)
    }

    fn picture(&self, page: PageIndex, side: LongestSide) -> Result<Picture, PdfError> {
        self.pages.picture(page, side)
    }
}

struct Shelf {
    store: Arc<MemoryStore>,
    library: Library,
    opened: Arc<AtomicU32>,
    state: Arc<AtomicU8>,
}

fn shelf() -> Shelf {
    let store = Arc::new(MemoryStore::default());
    let reader = Outlined::default();
    let (opened, state) = (reader.opened.clone(), reader.state.clone());
    let library = Library::new(store.clone(), store.clone(), Arc::new(reader));
    Shelf {
        store,
        library,
        opened,
        state,
    }
}

fn added(shelf: &Shelf) -> BookId {
    let added = add(&shelf.library, 1, "outlined", FILE);
    added.expect("added").book.id
}

/// A book of which only the labels were looked for.
fn saved_before(shelf: &Shelf) -> BookId {
    let book = samples::book(1);
    let file: Arc<[u8]> = Arc::from(FILE.as_bytes());
    let pages = [samples::page(0, ""), samples::page(1, "")];
    let store = &shelf.store;
    run(gateway_store::FileStore::put_file(
        &**store,
        &scope(1),
        &book.hash,
        file,
    ))
    .expect("the file");
    run(store.add_book(&scope(1), &book, &pages, &[])).expect("the book");
    run(store.set_labels(&scope(1), book.id, &[None, None])).expect("the labels");
    book.id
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
    let shelf = shelf();

    let book = added(&shelf);

    assert_eq!(sections(&shelf, book), of_the_file());
    assert_eq!(waiting(&shelf), []);
}

#[test]
fn a_book_from_before_gets_its_sections_and_is_not_read_again() {
    let shelf = shelf();
    let book = saved_before(&shelf);

    let failed = run(shelf.library.fill_old_books()).expect("filled");
    let again = run(shelf.library.fill_old_books()).expect("nothing left");

    assert!(failed.is_empty() && again.is_empty());
    assert_eq!(sections(&shelf, book), of_the_file());
    assert_eq!(shelf.opened.load(Ordering::SeqCst), 1);
}

#[test]
fn a_book_whose_outline_is_lost_is_added_and_waits() {
    let shelf = shelf();
    shelf.state.store(LOST, Ordering::SeqCst);

    let book = added(&shelf);

    assert_eq!(sections(&shelf, book), []);
    assert_eq!(waiting(&shelf).len(), 1);
    let failed = run(shelf.library.fill_old_books()).expect("tried");
    assert_eq!(failed.len(), 1);
    shelf.state.store(SOUND, Ordering::SeqCst);
    run(shelf.library.fill_old_books()).expect("filled");
    assert_eq!(sections(&shelf, book), of_the_file());
}

#[test]
fn a_table_of_contents_that_cannot_be_read_is_none_and_looked_at() {
    let shelf = shelf();
    shelf.state.store(UNREADABLE, Ordering::SeqCst);

    let book = added(&shelf);

    assert_eq!(sections(&shelf, book), []);
    assert_eq!(waiting(&shelf), []);
}
