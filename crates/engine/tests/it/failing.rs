use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use contract::{Code, LongestSide, PageIndex, Picture};
use engine::{Books, Engine};
use gateway_pdf::{PageWords, PdfDocument, PdfError, PdfReader};
use pdf_local::LocalPdf;
use tempfile::TempDir;
use testkit::samples::scope;

use crate::{Hands, add_book, engine, engine_with};

const FIRST: PageIndex = PageIndex::new(0);

/// Documents that all give nothing more once `end` is called, until opened anew.
#[derive(Default)]
struct Mortal {
    opened: AtomicUsize,
    ends: Arc<AtomicUsize>,
    /// Every document is lost, also a new one.
    broken: Arc<AtomicBool>,
    /// Every call fails and its document answers on.
    flawed: Arc<AtomicBool>,
}

struct Document {
    pages: Box<dyn PdfDocument>,
    born: usize,
    ends: Arc<AtomicUsize>,
    broken: Arc<AtomicBool>,
    flawed: Arc<AtomicBool>,
}

impl PdfReader for Mortal {
    fn open(&self, pdf: Arc<[u8]>) -> Result<Box<dyn PdfDocument>, PdfError> {
        self.opened.fetch_add(1, Ordering::SeqCst);
        Ok(Box::new(Document {
            pages: LocalPdf.open(pdf)?,
            born: self.ends.load(Ordering::SeqCst),
            ends: Arc::clone(&self.ends),
            broken: Arc::clone(&self.broken),
            flawed: Arc::clone(&self.flawed),
        }))
    }
}

impl Document {
    fn alive(&self) -> Result<&dyn PdfDocument, PdfError> {
        let ended = self.born != self.ends.load(Ordering::SeqCst);
        if ended || self.broken.load(Ordering::SeqCst) {
            return Err(PdfError::Lost);
        }
        if self.flawed.load(Ordering::SeqCst) {
            return Err(PdfError::Failed);
        }
        Ok(self.pages.as_ref())
    }
}

impl PdfDocument for Document {
    fn page_count(&self) -> u32 {
        self.pages.page_count()
    }

    fn words(&self, page: PageIndex) -> Result<PageWords, PdfError> {
        self.alive()?.words(page)
    }

    fn picture(&self, page: PageIndex, side: LongestSide) -> Result<Picture, PdfError> {
        self.alive()?.picture(page, side)
    }
}

/// An engine with one book that has been looked at, so it is kept open.
async fn shelved() -> (TempDir, Engine, Arc<Mortal>, contract::BookId) {
    let dir = TempDir::new().expect("a folder");
    let reader = Arc::new(Mortal::default());
    let engine = engine_with(dir.path(), reader.clone(), Arc::new(Hands::default()));
    let book = add_book(&engine, &scope(1), "France").await;
    let page = engine.books().page(&scope(1), book, FIRST).await;
    page.expect("a page");
    (dir, engine, reader, book)
}

fn opened(reader: &Mortal) -> usize {
    reader.opened.load(Ordering::SeqCst)
}

/// Ends every open document, and says how many were opened until now.
fn end_all(reader: &Mortal) -> usize {
    reader.ends.fetch_add(1, Ordering::SeqCst);
    opened(reader)
}

async fn page_code(books: &Books, book: contract::BookId, page: PageIndex) -> Option<Code> {
    let read = books.page(&scope(1), book, page).await;
    read.err().map(|error| error.code)
}

async fn look(books: &Books, book: contract::BookId, at_picture: bool) -> Option<Code> {
    if at_picture {
        let picture = books.picture(&scope(1), book, FIRST, 100).await;
        return picture.err().map(|error| error.code);
    }
    page_code(books, book, FIRST).await
}

#[tokio::test]
async fn a_book_whose_document_is_lost_is_opened_again_for_the_next_request() {
    let (_dir, engine, reader, book) = shelved().await;
    let books = engine.books();

    for looks_at_picture in [false, true] {
        let before = end_all(&reader);
        for (code, more) in [(Some(Code::NotReadable), 0), (None, 1)] {
            let failed = look(&books, book, looks_at_picture).await;
            assert_eq!((failed, opened(&reader)), (code, before + more));
        }
    }
}

#[tokio::test]
async fn a_page_that_always_loses_its_document_opens_its_book_once_for_each_request() {
    let (_dir, engine, reader, book) = shelved().await;
    reader.broken.store(true, Ordering::SeqCst);
    let before = opened(&reader);

    for more in 0..3 {
        let failed = page_code(&engine.books(), book, FIRST).await;
        assert_eq!(failed, Some(Code::NotReadable));
        assert_eq!(opened(&reader), before + more);
    }
}

#[tokio::test]
async fn a_page_that_fails_keeps_the_book_open() {
    let (_dir, engine, reader, book) = shelved().await;
    reader.flawed.store(true, Ordering::SeqCst);
    let before = opened(&reader);

    for _ in 0..2 {
        let failed = page_code(&engine.books(), book, FIRST).await;
        assert_eq!((failed, opened(&reader)), (Some(Code::NotReadable), before));
    }
}

#[tokio::test]
async fn a_page_too_large_to_draw_cannot_be_read_and_is_no_file_too_large() {
    let (_dir, engine, _clock) = engine();
    let objects = [
        "<< /Type /Catalog /Pages 2 0 R >>",
        "<< /Type /Pages /Kids [3 0 R] /Count 1 >>",
        "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 30000 200] >>",
    ];
    let pdf = testkit::pdf::file(&objects.map(str::to_owned), "");
    let books = engine.books();
    let added = books.add(&scope(1), "Wide".to_owned(), pdf.into()).await;
    let added = added.expect("a book with a page that cannot be read");

    let failed = page_code(&books, added.book.id, FIRST).await;

    assert_eq!((added.pages_unread, failed), (1, Some(Code::NotReadable)));
}

#[tokio::test]
async fn a_page_that_is_not_there_keeps_the_book_open() {
    let (_dir, engine, reader, book) = shelved().await;
    let books = engine.books();
    let before = opened(&reader);

    let missing = page_code(&books, book, PageIndex::new(9)).await;
    assert_eq!(missing, Some(Code::NotFound));
    assert_eq!(page_code(&books, book, FIRST).await, None);
    assert_eq!(opened(&reader), before);
}

#[tokio::test]
async fn a_program_chooses_the_reader_of_a_database_it_opens() {
    let dir = TempDir::new().expect("a folder");
    let reader = Arc::new(Mortal::default());
    let engine = Engine::open_with(&dir.path().join("db"), reader.clone()).expect("opened");

    add_book(&engine, &scope(1), "France").await;

    assert_eq!(opened(&reader), 1);
}
