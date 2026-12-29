use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

use contract::{BookId, LongestSide, PageIndex, Picture};
use feature_library::Library;
use gateway_pdf::{PageWords, PdfDocument, PdfError, PdfReader};
use gateway_store::{Book, FileStore, LibraryStore, PageText};
use testkit::samples::{self, scope};
use testkit::{MemoryStore, run};

use crate::fake::{Reader, add};

const FILE: &str = "one\x0ctwo";

/// Numbers the first page `ii` and no other, and counts the files opened.
#[derive(Default)]
struct Numbered {
    opened: Arc<AtomicU32>,
    lost: Arc<AtomicBool>,
}

struct Document {
    pages: Box<dyn PdfDocument>,
    lost: Arc<AtomicBool>,
}

impl PdfReader for Numbered {
    fn open(&self, pdf: Arc<[u8]>) -> Result<Box<dyn PdfDocument>, PdfError> {
        self.opened.fetch_add(1, Ordering::SeqCst);
        let pages = Reader.open(pdf)?;
        let lost = Arc::clone(&self.lost);
        Ok(Box::new(Document { pages, lost }))
    }
}

impl PdfDocument for Document {
    fn page_count(&self) -> u32 {
        self.pages.page_count()
    }

    fn label(&self, page: PageIndex) -> Result<Option<String>, PdfError> {
        if self.lost.load(Ordering::SeqCst) {
            return Err(PdfError::Lost);
        }
        Ok((page.get() == 0).then(|| "ii".to_owned()))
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
    lost: Arc<AtomicBool>,
}

fn shelf() -> Shelf {
    let store = Arc::new(MemoryStore::default());
    let reader = Numbered::default();
    let (opened, lost) = (reader.opened.clone(), reader.lost.clone());
    let library = Library::new(store.clone(), store.clone(), Arc::new(reader));
    Shelf {
        store,
        library,
        opened,
        lost,
    }
}

/// A book as an earlier version saved it: nobody looked for its labels.
fn saved_before(store: &MemoryStore, number: u64) -> BookId {
    let book: Book = samples::book(number);
    let pages = [0, 1].map(|at| PageText {
        page: PageIndex::new(at),
        text: String::new(),
    });
    let file: Arc<[u8]> = Arc::from(FILE.as_bytes());
    run(store.put_file(&scope(1), &book.hash, file)).expect("the file");
    run(store.add_book(&scope(1), &book, &pages, &[])).expect("the book");
    book.id
}

fn added(shelf: &Shelf) -> BookId {
    let added = add(&shelf.library, 1, "numbered", FILE);
    added.expect("added").book.id
}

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

    let book = added(&shelf);

    assert_eq!(labels(&shelf, book), [Some("ii".to_owned()), None]);
    assert_eq!(waiting(&shelf), 0);
}

#[test]
fn a_book_from_before_gets_its_labels_and_is_not_read_again() {
    let shelf = shelf();
    let book = saved_before(&shelf.store, 1);

    let failed = run(shelf.library.label_old_books()).expect("labelled");
    let again = run(shelf.library.label_old_books()).expect("nothing left");

    assert!(failed.is_empty() && again.is_empty());
    assert_eq!(labels(&shelf, book), [Some("ii".to_owned()), None]);
    assert_eq!(shelf.opened.load(Ordering::SeqCst), 1);
}

#[test]
fn a_book_whose_document_is_lost_waits_for_the_next_start() {
    let shelf = shelf();
    let book = saved_before(&shelf.store, 1);
    shelf.lost.store(true, Ordering::SeqCst);

    let failed = run(shelf.library.label_old_books()).expect("tried");

    assert_eq!(failed.len(), 1);
    assert_eq!(waiting(&shelf), 1);
    shelf.lost.store(false, Ordering::SeqCst);
    run(shelf.library.label_old_books()).expect("labelled");
    assert_eq!(labels(&shelf, book), [Some("ii".to_owned()), None]);
}

#[test]
fn a_book_is_added_even_when_its_labels_cannot_be_read() {
    let shelf = shelf();
    shelf.lost.store(true, Ordering::SeqCst);

    let book = added(&shelf);

    assert_eq!(labels(&shelf, book), [None, None]);
    assert_eq!(waiting(&shelf), 1);
}

#[test]
fn a_book_that_cannot_be_opened_does_not_stop_the_others() {
    let shelf = shelf();
    let without_a_file = samples::book(2);
    run(shelf.store.add_book(&scope(1), &without_a_file, &[], &[])).expect("the book");
    let book = saved_before(&shelf.store, 1);

    let failed = run(shelf.library.label_old_books()).expect("tried");

    assert_eq!(failed.len(), 1);
    assert_eq!(labels(&shelf, book), [Some("ii".to_owned()), None]);
}
