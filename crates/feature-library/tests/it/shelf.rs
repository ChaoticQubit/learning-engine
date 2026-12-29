use std::sync::atomic::{AtomicU8, AtomicU32, Ordering};
use std::sync::{Arc, Mutex};

use contract::{BookId, LongestSide, PageIndex, Picture};
use feature_library::Library;
use gateway_pdf::{Outline, OutlineEntry, PageWords, PdfDocument, PdfError, PdfReader};
use gateway_store::{Book, FileStore, LibraryStore, PageText};
use testkit::samples::{self, scope};
use testkit::{MemoryStore, run};

use crate::fake::{Reader, add};

/// What the reader gives for labels and the table of contents.
pub(crate) const SOUND: u8 = 0;
pub(crate) const LOST: u8 = 1;
/// The table of contents alone cannot be read.
pub(crate) const UNREADABLE: u8 = 2;

/// What the files of a shelf hold, and what was done with them.
#[derive(Clone, Default)]
pub(crate) struct Stage {
    pub(crate) opened: Arc<AtomicU32>,
    pub(crate) state: Arc<AtomicU8>,
    pub(crate) outline: Arc<Mutex<Vec<OutlineEntry>>>,
}

/// Numbers the first page `ii` and no other, and counts the files opened.
struct Staged(Stage);

struct Document {
    pages: Box<dyn PdfDocument>,
    stage: Stage,
}

impl PdfReader for Staged {
    fn open(&self, pdf: Arc<[u8]>) -> Result<Box<dyn PdfDocument>, PdfError> {
        self.0.opened.fetch_add(1, Ordering::SeqCst);
        let pages = Reader.open(pdf)?;
        let stage = self.0.clone();
        Ok(Box::new(Document { pages, stage }))
    }
}

impl PdfDocument for Document {
    fn page_count(&self) -> u32 {
        self.pages.page_count()
    }

    fn label(&self, page: PageIndex) -> Result<Option<String>, PdfError> {
        if self.stage.state.load(Ordering::SeqCst) == LOST {
            return Err(PdfError::Lost);
        }
        Ok((page.get() == 0).then(|| "ii".to_owned()))
    }

    fn outline(&self) -> Result<Outline, PdfError> {
        match self.stage.state.load(Ordering::SeqCst) {
            LOST => Err(PdfError::Lost),
            UNREADABLE => Err(PdfError::Failed),
            _ => {
                let entries = self.stage.outline.lock().expect("the outline");
                Ok(Outline::new(entries.clone()).expect("an outline"))
            }
        }
    }

    fn words(&self, page: PageIndex) -> Result<PageWords, PdfError> {
        self.pages.words(page)
    }

    fn picture(&self, page: PageIndex, side: LongestSide) -> Result<Picture, PdfError> {
        self.pages.picture(page, side)
    }
}

pub(crate) struct Shelf {
    pub(crate) store: Arc<MemoryStore>,
    pub(crate) library: Library,
    pub(crate) stage: Stage,
}

pub(crate) fn shelf() -> Shelf {
    let store = Arc::new(MemoryStore::default());
    let stage = Stage::default();
    let reader = Arc::new(Staged(stage.clone()));
    let library = Library::new(store.clone(), store.clone(), reader);
    Shelf {
        store,
        library,
        stage,
    }
}

impl Shelf {
    pub(crate) fn added(&self, file: &str) -> BookId {
        let added = add(&self.library, 1, "numbered", file);
        added.expect("added").book.id
    }

    /// A book of two pages as an earlier version saved it: nobody looked at
    /// its file.
    pub(crate) fn saved_before(&self, number: u64, file: &str) -> BookId {
        let book: Book = samples::book(number);
        let pages = [0, 1].map(|at| PageText {
            page: PageIndex::new(at),
            text: String::new(),
        });
        let file: Arc<[u8]> = Arc::from(file.as_bytes());
        run(self.store.put_file(&scope(1), &book.hash, file)).expect("the file");
        run(self.store.add_book(&scope(1), &book, &pages, &[])).expect("the book");
        book.id
    }

    /// Fills the old books twice: nothing fails and one file is opened once.
    pub(crate) fn fill_once(&self) {
        let failed = run(self.library.fill_old_books()).expect("filled");
        let again = run(self.library.fill_old_books()).expect("nothing left");

        assert!(failed.is_empty() && again.is_empty());
        assert_eq!(self.stage.opened.load(Ordering::SeqCst), 1);
    }
}
