use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

use contract::{LongestSide, PageIndex, Picture};
use feature_library::{Library, LibraryError};
use gateway_pdf::{PageWords, PdfDocument, PdfError, PdfReader};
use gateway_store::LibraryStore;
use testkit::samples::scope;
use testkit::{MemoryStore, run};

use crate::fake::{add, library};

/// A book of the most pages there may be, each with four bytes of text. It
/// counts the pages that are read.
#[derive(Clone, Default)]
struct Counting {
    read: Arc<AtomicU32>,
}

impl PdfReader for Counting {
    fn open(&self, _: Arc<[u8]>) -> Result<Box<dyn PdfDocument>, PdfError> {
        Ok(Box::new(self.clone()))
    }
}

impl PdfDocument for Counting {
    fn page_count(&self) -> u32 {
        5000
    }

    fn words(&self, _: PageIndex) -> Result<PageWords, PdfError> {
        self.read.fetch_add(1, Ordering::SeqCst);
        PageWords::new("page".to_owned(), Vec::new()).map_err(|_| PdfError::Failed)
    }

    fn picture(&self, _: PageIndex, _: LongestSide) -> Result<Picture, PdfError> {
        Err(PdfError::Failed)
    }
}

#[test]
fn takes_text_up_to_the_limit_and_no_more() {
    let library = library().taking_text_up_to(8);

    assert!(add(&library, 1, "Fits", "four\x0cfive").is_ok());
    let over = add(&library, 1, "Over", "four\x0cfives");
    assert_eq!(over, Err(LibraryError::TooMuchText));
}

#[test]
fn the_limit_on_text_counts_bytes() {
    let library = library().taking_text_up_to(7);

    let over = add(&library, 1, "Accents", "éééé");
    assert_eq!(over, Err(LibraryError::TooMuchText));
}

#[test]
fn reading_ends_at_the_page_that_passes_the_limit_and_nothing_is_kept() {
    let reader = Counting::default();
    let read = Arc::clone(&reader.read);
    let store = Arc::new(MemoryStore::default());
    let library = Library::new(store.clone(), store.clone(), Arc::new(reader));

    let refused = add(&library.taking_text_up_to(10), 1, "Book", "a");

    assert_eq!(refused, Err(LibraryError::TooMuchText));
    assert_eq!(read.load(Ordering::SeqCst), 3);
    assert_eq!(run(store.books(&scope(1))), Ok(Vec::new()));
}
