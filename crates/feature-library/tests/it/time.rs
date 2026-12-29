use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use contract::{LongestSide, PageIndex, Picture};
use feature_library::{Library, LibraryError};
use gateway_pdf::{PageWords, PdfDocument, PdfError, PdfReader};
use gateway_store::LibraryStore;
use testkit::samples::scope;
use testkit::{MemoryStore, run};

use crate::fake::add;

const SHORT: Duration = Duration::from_millis(200);
const PAGE: Duration = Duration::from_millis(5);

/// A book of the most pages there may be, each of which takes a while. When
/// `stuck`, a page takes all the time that the book has left and ends the
/// document.
#[derive(Clone, Default)]
struct Slow {
    stuck: bool,
    opened: Arc<AtomicU32>,
    read: Arc<AtomicU32>,
}

struct Document {
    slow: Slow,
    end: Option<Instant>,
}

impl Slow {
    fn document(&self, end: Option<Instant>) -> Result<Box<dyn PdfDocument>, PdfError> {
        self.opened.fetch_add(1, Ordering::SeqCst);
        let slow = self.clone();
        Ok(Box::new(Document { slow, end }))
    }
}

impl PdfReader for Slow {
    fn open(&self, _: Arc<[u8]>) -> Result<Box<dyn PdfDocument>, PdfError> {
        self.document(None)
    }

    fn open_until(&self, _: Arc<[u8]>, end: Instant) -> Result<Box<dyn PdfDocument>, PdfError> {
        self.document(Some(end))
    }
}

impl PdfDocument for Document {
    fn page_count(&self) -> u32 {
        5000
    }

    fn words(&self, _: PageIndex) -> Result<PageWords, PdfError> {
        self.slow.read.fetch_add(1, Ordering::SeqCst);
        if let (true, Some(end)) = (self.slow.stuck, self.end) {
            thread::sleep(end.saturating_duration_since(Instant::now()));
            return Err(PdfError::Lost);
        }
        thread::sleep(PAGE);
        Err(PdfError::Failed)
    }

    fn picture(&self, _: PageIndex, _: LongestSide) -> Result<Picture, PdfError> {
        Err(PdfError::Failed)
    }
}

/// What adding the book of `slow` within `SHORT` says, and that nothing is kept.
fn refusal(slow: Slow) -> Option<LibraryError> {
    let store = Arc::new(MemoryStore::default());
    let library = Library::new(store.clone(), store.clone(), Arc::new(slow));
    let refused = add(&library.reading_within(SHORT), 1, "Book", "a").err();
    assert_eq!(run(store.books(&scope(1))), Ok(Vec::new()));
    refused
}

#[test]
fn a_book_that_takes_too_long_is_refused() {
    let slow = Slow::default();
    let read = Arc::clone(&slow.read);

    assert_eq!(refusal(slow), Some(LibraryError::TooSlow));
    assert!(read.load(Ordering::SeqCst) < 5000);
}

#[test]
fn a_call_that_uses_up_the_time_refuses_the_book_without_another_try() {
    let slow = Slow {
        stuck: true,
        ..Slow::default()
    };
    let (opened, read) = (Arc::clone(&slow.opened), Arc::clone(&slow.read));

    assert_eq!(refusal(slow), Some(LibraryError::TooSlow));
    assert_eq!(read.load(Ordering::SeqCst), 1);
    assert!(opened.load(Ordering::SeqCst) <= 2);
}
