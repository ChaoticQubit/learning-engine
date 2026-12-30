use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use async_trait::async_trait;
use contract::{
    AddedBook, BookId, CharRange, LongestSide, PageIndex, Picture, Rect, Scope, Timestamp,
};
use feature_library::{Library, LibraryError};
use gateway_pdf::{PageWords, PdfDocument, PdfError, PdfReader, Word};
use gateway_store::{Book, LibraryStore, NewJob, PageText, StoreError, StoredSection, Unfilled};
use testkit::{MemoryStore, run};

/// Reads a made-up file: text in which `\x0c` starts a new page. The words are
/// those between spaces, and each line of the text is a line of the page.
pub(crate) struct Reader;

impl PdfReader for Reader {
    fn open(&self, pdf: Arc<[u8]>) -> Result<Box<dyn PdfDocument>, PdfError> {
        if pdf.first() == Some(&0) {
            return Err(PdfError::Damaged);
        }
        let text = std::str::from_utf8(&pdf).map_err(|_| PdfError::Damaged)?;
        let pages = text.split('\x0c').filter(|_| !text.is_empty());
        Ok(Box::new(Document(pages.map(str::to_owned).collect())))
    }
}

/// A page that cannot be read.
pub(crate) const BAD_PAGE: &str = "\x07";

struct Document(Vec<String>);

impl PdfDocument for Document {
    fn page_count(&self) -> u32 {
        u32::try_from(self.0.len()).expect("few pages")
    }

    fn words(&self, page: PageIndex) -> Result<PageWords, PdfError> {
        let count = self.page_count();
        let text = self.0.get(page.get() as usize);
        let text = text.ok_or(PdfError::NoSuchPage { page, count })?;
        if text == BAD_PAGE {
            return Err(PdfError::Failed);
        }
        PageWords::new(text.clone(), words(text)).map_err(|_| PdfError::Failed)
    }

    fn picture(&self, page: PageIndex, _: LongestSide) -> Result<Picture, PdfError> {
        let shade = u8::try_from(page.get()).expect("few pages");
        Picture::new(1, 1, vec![shade; 4]).map_err(|_| PdfError::Failed)
    }
}

fn words(text: &str) -> Vec<Word> {
    let mut words = Vec::new();
    let mut before = 0;
    for (line, content) in text.split('\n').enumerate() {
        let mut start = before;
        for part in content.split(' ') {
            let end = start + part.chars().count() as u32;
            if end > start {
                words.push(word(line as u32, start - before, start, end));
            }
            start = end + 1;
        }
        before += content.chars().count() as u32 + 1;
    }
    words
}

fn word(line: u32, column: u32, start: u32, end: u32) -> Word {
    let left = f64::from(column) / 100.0;
    let right = left + f64::from(end - start) / 100.0;
    let top = f64::from(line) / 10.0;
    Word {
        range: CharRange::new(start, end).expect("not empty"),
        place: Rect::new(left, top, right, top + 0.05).expect("on the page"),
    }
}

/// A store whose next save of a book fails.
pub(crate) struct FailsOnce {
    inner: Arc<MemoryStore>,
    failing: AtomicBool,
}

#[async_trait]
impl LibraryStore for FailsOnce {
    async fn add_book(
        &self,
        scope: &Scope,
        book: &Book,
        pages: &[PageText],
        announce: &[NewJob],
    ) -> Result<(), StoreError> {
        if self.failing.swap(false, Ordering::SeqCst) {
            return Err(StoreError::Unavailable("made up".to_owned()));
        }
        self.inner.add_book(scope, book, pages, announce).await
    }

    async fn books(&self, scope: &Scope) -> Result<Vec<Book>, StoreError> {
        self.inner.books(scope).await
    }

    async fn book(&self, scope: &Scope, id: BookId) -> Result<Option<Book>, StoreError> {
        self.inner.book(scope, id).await
    }

    async fn page(
        &self,
        scope: &Scope,
        book: BookId,
        page: PageIndex,
    ) -> Result<PageText, StoreError> {
        self.inner.page(scope, book, page).await
    }

    async fn labels(&self, scope: &Scope, book: BookId) -> Result<Vec<Option<String>>, StoreError> {
        self.inner.labels(scope, book).await
    }

    async fn set_labels(
        &self,
        scope: &Scope,
        book: BookId,
        labels: &[Option<String>],
    ) -> Result<(), StoreError> {
        self.inner.set_labels(scope, book, labels).await
    }

    async fn sections(
        &self,
        scope: &Scope,
        book: BookId,
    ) -> Result<Vec<StoredSection>, StoreError> {
        self.inner.sections(scope, book).await
    }

    async fn set_sections(
        &self,
        scope: &Scope,
        book: BookId,
        sections: &[StoredSection],
    ) -> Result<(), StoreError> {
        self.inner.set_sections(scope, book, sections).await
    }

    async fn remove_book(&self, scope: &Scope, id: BookId) -> Result<(), StoreError> {
        self.inner.remove_book(scope, id).await
    }

    async fn unfilled(&self) -> Result<Vec<Unfilled>, StoreError> {
        self.inner.unfilled().await
    }
}

pub(crate) fn library() -> Library {
    let store = Arc::new(MemoryStore::default());
    Library::new(store.clone(), store, Arc::new(Reader))
}

pub(crate) fn library_that_fails_once() -> Library {
    let inner = Arc::new(MemoryStore::default());
    let books = FailsOnce {
        inner: inner.clone(),
        failing: AtomicBool::new(true),
    };
    Library::new(Arc::new(books), inner, Arc::new(Reader))
}

pub(crate) fn add(
    library: &Library,
    learner: u128,
    title: &str,
    file: &str,
) -> Result<AddedBook, LibraryError> {
    let read = library.read(Arc::from(file.as_bytes()))?;
    let now = Timestamp::from_millis(7);
    run(library.add(&testkit::samples::scope(learner), now, title, read))
}
