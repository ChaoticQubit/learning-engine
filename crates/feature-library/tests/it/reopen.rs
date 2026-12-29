use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

use contract::{LongestSide, PageIndex, Picture};
use feature_library::{Library, LibraryError};
use gateway_pdf::{PageWords, PdfDocument, PdfError, PdfReader};
use gateway_store::LibraryStore;
use testkit::samples::scope;
use testkit::{MemoryStore, run};

use crate::fake::{BAD_PAGE, Reader, add};

/// A page after which its document gives nothing more.
const LAST_BREATH: &str = "\x1b";
/// A page on which the first document to reach it is lost, and no later one.
const STUMBLE: &str = "good";

/// Counts how often a file is opened.
#[derive(Default)]
struct Mortal {
    opened: Arc<AtomicU32>,
    stumbled: Arc<AtomicBool>,
}

struct Document {
    pages: Box<dyn PdfDocument>,
    ended: AtomicBool,
    stumbled: Arc<AtomicBool>,
}

impl PdfReader for Mortal {
    fn open(&self, pdf: Arc<[u8]>) -> Result<Box<dyn PdfDocument>, PdfError> {
        self.opened.fetch_add(1, Ordering::SeqCst);
        let pages = Reader.open(pdf)?;
        let ended = AtomicBool::new(false);
        let stumbled = Arc::clone(&self.stumbled);
        Ok(Box::new(Document {
            pages,
            ended,
            stumbled,
        }))
    }
}

impl PdfDocument for Document {
    fn page_count(&self) -> u32 {
        self.pages.page_count()
    }

    fn words(&self, page: PageIndex) -> Result<PageWords, PdfError> {
        let words = self.pages.words(page)?;
        let first = || !self.stumbled.swap(true, Ordering::SeqCst);
        let ends = words.text() == LAST_BREATH || (words.text() == STUMBLE && first());
        if self.ended.fetch_or(ends, Ordering::SeqCst) || ends {
            return Err(PdfError::Lost);
        }
        Ok(words)
    }

    fn picture(&self, page: PageIndex, side: LongestSide) -> Result<Picture, PdfError> {
        self.pages.picture(page, side)
    }
}

fn library() -> (Library, Arc<MemoryStore>, Arc<AtomicU32>) {
    let store = Arc::new(MemoryStore::default());
    let reader = Mortal::default();
    let opened = Arc::clone(&reader.opened);
    let library = Library::new(store.clone(), store.clone(), Arc::new(reader));
    (library, store, opened)
}

#[test]
fn a_good_page_on_which_the_document_is_lost_once_keeps_its_text() {
    let (library, store, opened) = library();

    let added = add(&library, 1, "Book", "a\x0cgood\x0cb").expect("added");

    assert_eq!((added.pages_unread, opened.load(Ordering::SeqCst)), (0, 2));
    let second = run(store.page(&scope(1), added.book.id, PageIndex::new(1)));
    assert_eq!(second.expect("a page").text, STUMBLE);
}

#[test]
fn the_pages_after_a_lost_document_are_read_from_a_new_one() {
    let (library, store, opened) = library();
    let file = "a\x0c\x1b\x0cb\x0c\x1b\x0cc\x0c\x1b\x0cd";

    let added = add(&library, 1, "Book", file).expect("added");

    assert_eq!((added.pages, added.has_text), (7, true));
    assert_eq!(added.pages_unread, 3);
    assert_eq!(opened.load(Ordering::SeqCst), 7);
    let texts = (0..7).map(|at| {
        let page = run(store.page(&scope(1), added.book.id, PageIndex::new(at)));
        page.expect("a page").text
    });
    assert_eq!(texts.collect::<Vec<_>>(), ["a", "", "b", "", "c", "", "d"]);
}

#[test]
fn a_fourth_page_that_loses_its_document_refuses_the_book() {
    let (library, store, opened) = library();
    let file = "a\x0c\x1b\x0c\x1b\x0c\x1b\x0c\x1b\x0cb";

    let refused = add(&library, 1, "Book", file);

    assert_eq!(refused, Err(LibraryError::Pdf(PdfError::Lost)));
    assert_eq!(opened.load(Ordering::SeqCst), 7);
    assert_eq!(run(store.books(&scope(1))), Ok(Vec::new()));
}

#[test]
fn pages_that_fail_are_kept_without_text_however_many_there_are() {
    let (library, store, opened) = library();
    let mut pages = vec![BAD_PAGE; 20];
    pages.extend(["a"; 10]);

    let added = add(&library, 1, "Book", &pages.join("\x0c")).expect("added");

    assert_eq!((added.pages, added.pages_unread), (30, 20));
    assert_eq!(opened.load(Ordering::SeqCst), 1);
    let last = run(store.page(&scope(1), added.book.id, PageIndex::new(29)));
    assert_eq!(last.expect("a page").text, "a");
}
