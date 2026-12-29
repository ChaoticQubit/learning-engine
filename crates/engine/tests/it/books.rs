use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{Receiver, channel};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use contract::{BookId, CharRange, Code, PageIndex, Scope};
use engine::{Engine, EngineError};
use feature_library::LibraryError;
use gateway_pdf::{PdfDocument, PdfError, PdfReader};
use pdf_local::LocalPdf;
use tempfile::TempDir;

use testkit::samples::scope;

use crate::{Hands, add_book, engine, engine_with};

const FIRST: PageIndex = PageIndex::new(0);

#[derive(Default)]
struct Counting(AtomicUsize);

impl PdfReader for Counting {
    fn open(&self, pdf: Arc<[u8]>) -> Result<Box<dyn PdfDocument>, PdfError> {
        self.0.fetch_add(1, Ordering::SeqCst);
        LocalPdf.open(pdf)
    }
}

/// Opens a file only once it is told to, and gives up after a while.
struct Parked(Mutex<Receiver<()>>);

impl PdfReader for Parked {
    fn open(&self, pdf: Arc<[u8]>) -> Result<Box<dyn PdfDocument>, PdfError> {
        let told = self.0.lock().map_err(|_| PdfError::Failed)?;
        let wait = Duration::from_secs(5);
        told.recv_timeout(wait).map_err(|_| PdfError::Failed)?;
        LocalPdf.open(pdf)
    }
}

/// How many files a look at `book` made the reader open.
async fn opens(reader: &Counting, engine: &Engine, scope: &Scope, book: BookId) -> usize {
    let before = reader.0.load(Ordering::SeqCst);
    engine
        .books()
        .page(scope, book, FIRST)
        .await
        .expect("a page");
    reader.0.load(Ordering::SeqCst) - before
}

/// An engine that counts its openings, with a book of learner 1 for each line.
async fn counting<const N: usize>(
    lines: [&str; N],
) -> (TempDir, Engine, Arc<Counting>, [BookId; N]) {
    let dir = TempDir::new().expect("a folder");
    let reader = Arc::new(Counting::default());
    let engine = engine_with(dir.path(), reader.clone(), Arc::new(Hands::default()));
    let mut books = [BookId::from_bytes([0; 16]); N];
    for (book, line) in books.iter_mut().zip(lines) {
        *book = add_book(&engine, &scope(1), line).await;
    }
    (dir, engine, reader, books)
}

#[tokio::test]
async fn a_book_goes_in_and_its_page_comes_out() {
    let (_dir, engine, _clock) = engine();
    let me = scope(1);
    let books = engine.books();
    let book = add_book(&engine, &me, "Water boils").await;
    let listed = books.list(&me).await.expect("a list");
    assert_eq!(
        listed.iter().map(|card| card.id).collect::<Vec<_>>(),
        [book]
    );
    let view = books.view(&me, book).await.expect("a view");
    assert_eq!((view.pages, view.book.id), (1, book));
    let page = books.page(&me, book, FIRST).await.expect("a page");
    assert_eq!((page.text.as_str(), page.words.len()), ("Water boils", 2));
    let range = CharRange::new(6, 7).expect("one character");
    let quote = books.quote(&me, book, FIRST, range).await.expect("a quote");
    assert_eq!(quote.text, "boils");
    let png = books
        .picture(&me, book, FIRST, 200)
        .await
        .expect("a picture");
    assert_eq!(png[..8], *b"\x89PNG\r\n\x1a\n");
    assert_eq!(png[16..24], [0, 0, 0, 200, 0, 0, 0, 100]);
}

#[tokio::test]
async fn a_book_that_cannot_be_used_says_why() {
    let (_dir, engine, _clock) = engine();
    let me = scope(1);
    let books = engine.books();
    let sample = || testkit::pdf::of_pages(&["a"]).into();
    let blank = books.add(&me, " ".into(), sample()).await;
    assert_eq!(blank.expect_err("no title").code, Code::Refused);
    let junk = books.add(&me, "t".into(), Arc::from(*b"junk")).await;
    assert_eq!(junk.expect_err("no PDF").code, Code::BadFile);
    let book = add_book(&engine, &me, "a").await;
    let beyond = books.page(&me, book, PageIndex::new(7)).await;
    assert_eq!(beyond.expect_err("one page").code, Code::NotFound);
    let nothing = books.view(&me, BookId::from_bytes([7; 16])).await;
    assert_eq!(nothing.expect_err("no such book").code, Code::NotFound);
    assert_eq!(engine::LARGEST_BOOK, 500_000_000);
    let flat = books.picture(&me, book, FIRST, 0).await;
    assert_eq!(flat.expect_err("no pixels").code, Code::Refused);
}

#[tokio::test]
async fn the_two_books_used_last_stay_open() {
    let (_dir, engine, reader, [a, b, c]) = counting(["a", "b", "c"]).await;
    let me = scope(1);
    let mut seen = Vec::new();
    for book in [a, a, b, a, c, a, b] {
        seen.push(opens(&reader, &engine, &me, book).await);
    }
    assert_eq!(seen, [1, 0, 1, 0, 1, 0, 1]);
}

#[tokio::test]
async fn a_book_that_is_not_there_takes_no_place() {
    let (_dir, engine, reader, [a, b]) = counting(["a", "b"]).await;
    let me = scope(1);
    for book in [a, b] {
        opens(&reader, &engine, &me, book).await;
    }
    let nothing = BookId::from_bytes([7; 16]);
    let missing = engine.books().page(&me, nothing, FIRST).await;
    assert_eq!(missing.expect_err("no such book").code, Code::NotFound);
    for book in [a, b] {
        assert_eq!(opens(&reader, &engine, &me, book).await, 0);
    }
}

#[tokio::test]
async fn an_open_book_is_only_for_its_learner() {
    let (_dir, engine, _clock) = engine();
    let book = add_book(&engine, &scope(1), "mine").await;
    let books = engine.books();
    books.page(&scope(1), book, FIRST).await.expect("mine");
    let theirs = books.page(&scope(2), book, FIRST).await;
    assert_eq!(theirs.expect_err("not theirs").code, Code::NotFound);
}

#[tokio::test]
async fn two_calls_for_a_closed_book_open_it_once() {
    let (_dir, engine, reader, [book]) = counting(["a"]).await;
    let me = scope(1);
    let books = engine.books();
    let before = reader.0.load(Ordering::SeqCst);
    let (one, two) = tokio::join!(books.page(&me, book, FIRST), books.page(&me, book, FIRST));
    assert!(one.is_ok() && two.is_ok());
    assert_eq!(reader.0.load(Ordering::SeqCst) - before, 1);
}

#[tokio::test(flavor = "current_thread")]
async fn reading_a_pdf_does_not_hold_up_other_calls() {
    let dir = TempDir::new().expect("a folder");
    let (tell, told) = channel();
    let reader = Arc::new(Parked(Mutex::new(told)));
    let engine = engine_with(dir.path(), reader, Arc::new(Hands::default()));
    let me = scope(1);
    let books = engine.books();
    let pdf: Arc<[u8]> = testkit::pdf::of_pages(&["a"]).into();
    let adding = tokio::spawn({
        let books = books.clone();
        async move { books.add(&me, "a".into(), pdf).await }
    });
    tokio::task::yield_now().await;
    assert!(books.list(&me).await.expect("a list").is_empty());
    tell.send(()).expect("the reader waits");
    let book = adding.await.expect("no panic").expect("added").book.id;
    let paging = tokio::spawn({
        let books = books.clone();
        async move { books.page(&me, book, FIRST).await }
    });
    tokio::task::yield_now().await;
    assert_eq!(books.list(&me).await.expect("a list").len(), 1);
    tell.send(()).expect("the reader waits");
    paging.await.expect("no panic").expect("a page");
}

#[test]
fn a_book_that_takes_too_long_is_refused_in_words_for_the_learner() {
    let refused = EngineError::from(LibraryError::TooSlow);

    assert_eq!(refused.code, Code::Refused);
    assert_eq!(refused.message, "reading this book takes too long");
}

#[test]
fn a_book_over_a_limit_on_its_content_is_refused_with_its_own_reason() {
    let said = |why| {
        let refused = EngineError::from(why);
        (refused.code, refused.message)
    };

    let text = (Code::Refused, "this book has too much text".to_owned());
    assert_eq!(said(LibraryError::TooMuchText), text);
    let pages = (
        Code::Refused,
        "this book has more than 5,000 pages".to_owned(),
    );
    assert_eq!(said(LibraryError::TooManyPages), pages);
}
